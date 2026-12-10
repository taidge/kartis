use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlElement, Window};

use crate::{SELECTION, Selection, catalog, js, navigation, shell};

mod controls;
mod events;
pub(crate) use controls::{change_setting, change_spring, change_variant};
pub(crate) use events::listen;

type Result<T = ()> = std::result::Result<T, JsValue>;

#[derive(Clone)]
struct Layout {
    variant: String,
    spacing: u32,
    settings: catalog::Settings,
}

thread_local! {
    static LAYOUTS: RefCell<BTreeMap<String, Layout>> = const { RefCell::new(BTreeMap::new()) };
    static DETAIL: Cell<bool> = const { Cell::new(false) };
    static SUSPENDED: Cell<bool> = const { Cell::new(false) };
    static AUTO: Cell<bool> = const { Cell::new(false) };
    static STAGE_HEIGHT: Cell<f64> = const { Cell::new(0.0) };
    static CODE_MODE: Cell<&'static str> = const { Cell::new("core") };
}

fn window() -> Window {
    web_sys::window().expect("browser window")
}
fn document() -> Document {
    window().document().expect("browser document")
}
fn el(id: &str) -> Result<Element> {
    document()
        .get_element_by_id(id)
        .ok_or_else(|| js(format!("Missing element #{id}")))
}
fn html(id: &str) -> Result<HtmlElement> {
    el(id)?.dyn_into().map_err(Into::into)
}
fn selection() -> Selection {
    SELECTION.with(|s| s.borrow().clone())
}
fn attr(node: &Element, key: &str, value: &str) -> Result {
    if node.get_attribute(key).as_deref() != Some(value) {
        node.set_attribute(key, value)?;
    }
    Ok(())
}
fn text(id: &str, value: &str) -> Result {
    let node = el(id)?;
    if node.text_content().as_deref() != Some(value) {
        node.set_text_content(Some(value));
    }
    Ok(())
}
fn hidden(id: &str, hide: bool) -> Result {
    html(id)?.set_hidden(hide);
    Ok(())
}
fn toggle_class(node: &Element, class: &str, on: bool) -> Result {
    node.class_list().toggle_with_force(class, on)?;
    Ok(())
}
fn apply_nodes(selector: &str, mut apply: impl FnMut(Element) -> Result) -> Result {
    let nodes = document().query_selector_all(selector)?;
    for i in 0..nodes.length() {
        if let Some(node) = nodes.item(i) {
            apply(node.unchecked_into())?;
        }
    }
    Ok(())
}

pub(super) fn report(error: JsValue) {
    let _ = events::set_auto(false);
    web_sys::console::error_1(&error);
    if let Ok(node) = html("error") {
        node.set_hidden(false);
        let message = error.as_string().unwrap_or_else(|| format!("{error:?}"));
        node.set_text_content(Some(&format!("Unable to update the chart. {message}")));
    }
}
fn push_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
}

fn highlight_rust(code: &str) -> String {
    let bytes = code.as_bytes();
    let mut out = String::with_capacity(code.len() * 2);
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            let end = code[i..]
                .find('\n')
                .map_or(bytes.len(), |offset| i + offset);
            out.push_str("<span class=\"tok-cmt\">");
            push_escaped(&mut out, &code[i..end]);
            out.push_str("</span>");
            i = end;
        } else if bytes[i] == b'"' {
            let mut end = i + 1;
            while end < bytes.len() {
                if bytes[end] == b'\\' {
                    end = (end + 2).min(bytes.len());
                } else if bytes[end] == b'"' {
                    end += 1;
                    break;
                } else {
                    end += 1;
                }
            }
            out.push_str("<span class=\"tok-str\">");
            push_escaped(&mut out, &code[i..end]);
            out.push_str("</span>");
            i = end;
        } else if bytes[i].is_ascii_digit()
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let mut end = i + 1;
            while end < bytes.len()
                && (bytes[end].is_ascii_alphanumeric()
                    || bytes[end] == b'_'
                    || (bytes[end] == b'.'
                        && end + 1 < bytes.len()
                        && bytes[end + 1].is_ascii_digit()))
            {
                end += 1;
            }
            out.push_str("<span class=\"tok-num\">");
            push_escaped(&mut out, &code[i..end]);
            out.push_str("</span>");
            i = end;
        } else if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let mut end = i + 1;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            let ident = &code[i..end];
            let class = if matches!(
                ident,
                "let" | "mut" | "for" | "in" | "if" | "else" | "true" | "false" | "fn" | "pub"
            ) {
                Some("tok-kw")
            } else if ident.starts_with(|c: char| c.is_ascii_uppercase()) {
                Some("tok-type")
            } else if bytes.get(end) == Some(&b'(') {
                Some("tok-fn")
            } else {
                None
            };
            if let Some(cls) = class {
                out.push_str("<span class=\"");
                out.push_str(cls);
                out.push_str("\">");
                push_escaped(&mut out, ident);
                out.push_str("</span>");
            } else {
                push_escaped(&mut out, ident);
            }
            i = end;
        } else {
            let ch = code[i..].chars().next().expect("valid utf8 boundary");
            let mut buf = [0u8; 4];
            push_escaped(&mut out, ch.encode_utf8(&mut buf));
            i += ch.len_utf8();
        }
    }
    out
}

fn panels() -> Result {
    let code = if CODE_MODE.get() == "glory" {
        crate::full_glory_code()?
    } else {
        crate::source_code()?
    };
    if html("panel-code")?.hidden() {
        text("code-output", &code)?;
    } else {
        el("code-output")?.set_inner_html(&highlight_rust(&code));
    }
    if !html("panel-data")?.hidden() {
        let json = crate::input_json()?;
        text("data-output", &json)?;
        if !html("data-editor-wrap")?.hidden() {
            let editor: web_sys::HtmlTextAreaElement = el("data-editor")?.unchecked_into();
            editor.set_value(&json);
        }
    }
    Ok(())
}
fn tab(name: &str) -> Result {
    apply_nodes("[data-tab]", |node| {
        attr(
            &node,
            "aria-selected",
            if node.get_attribute("data-tab").as_deref() == Some(name) {
                "true"
            } else {
                "false"
            },
        )
    })?;
    for panel in ["chart", "code", "data"] {
        hidden(&format!("panel-{panel}"), panel != name)?;
    }
    if name != "chart" {
        panels()?;
    }
    Ok(())
}
fn reduced() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
}
fn sync() -> Result {
    if SUSPENDED.get() {
        return Ok(());
    }
    let Some((frame, marks, error)) = crate::OWNER.with(|cell| -> Result<_> {
        let owner = cell.borrow();
        let Some(owner) = owner.as_ref() else {
            return Ok(None);
        };
        Ok(Some((
            owner.chart.snapshot().map_err(js)?,
            owner.sample.borrow().scene.marks.len(),
            owner.errors.borrow().last().cloned(),
        )))
    })?
    else {
        return Ok(());
    };
    if let Some(error) = error {
        return Err(js(error));
    }
    let s = selection();
    let root = document()
        .document_element()
        .ok_or_else(|| js("Missing document root"))?;
    let dataset = s.seed + 1;
    for (key, value) in [
        ("data-ready", "true"),
        ("data-renderer", s.renderer.as_str()),
        ("data-chart", s.slug.as_str()),
        (
            "data-animating",
            if frame.animating { "true" } else { "false" },
        ),
        ("data-dataset", &dataset.to_string()),
    ] {
        attr(&root, key, value)?;
    }
    text("dataset-status", &format!("Dataset {dataset}"))?;
    let reduced_motion = reduced();
    let instant = reduced_motion || !s.animate;
    let replay = el("replay-entrance")?.unchecked_into::<web_sys::HtmlButtonElement>();
    if replay.disabled() != instant {
        replay.set_disabled(instant);
    }
    toggle_class(&el("motion-status")?, "moving", frame.animating)?;
    let motion = if frame.animating {
        "Spring in motion"
    } else if instant {
        "Instant updates"
    } else {
        "Spring at rest"
    };
    text("motion-text", motion)?;
    text(
        "mark-count",
        &format!(
            "{marks} rendered marks · {} × {}",
            frame.width.round(),
            frame.height.round()
        ),
    )?;
    for mode in ["svg", "canvas"] {
        attr(
            &el(&format!("renderer-{mode}"))?,
            "aria-pressed",
            if s.renderer == mode { "true" } else { "false" },
        )?;
    }
    if let Some(node) = document().query_selector(".render-label")? {
        let value = format!(
            "{:.1} ms · {} · RUST / WASM",
            crate::last_render_ms(),
            s.renderer.to_uppercase()
        );
        if node.text_content().as_deref() != Some(&value) {
            node.set_text_content(Some(&value));
        }
    }
    text(
        "motion-note",
        if reduced_motion {
            "Reduced motion is enabled on your device. Data updates instantly."
        } else {
            "Adjust the spring or replay the entrance to see how the chart moves."
        },
    )
}

fn mount(s: &Selection) -> Result {
    hidden("error", true)?;
    STAGE_HEIGHT.set(el("chart-stage")?.get_bounding_client_rect().height());
    crate::mount_chart(
        &s.slug,
        &s.renderer,
        s.animate,
        &s.preset,
        &s.theme,
        &serde_json::json!([s.variant, s.settings.0]).to_string(),
        s.spacing,
    )?;
    events::observe_controls()?;
    panels()?;
    sync()
}
pub(super) fn navigate(slug: Option<&str>, push: bool) -> Result {
    let detail = slug.is_some();
    let slug = slug.unwrap_or("line");
    let kind = catalog::KINDS
        .iter()
        .find(|kind| kind.slug == slug)
        .ok_or_else(|| js(format!("Unknown chart {slug}")))?;
    let mut s = selection();
    let entering = detail && (!DETAIL.get() || s.slug != slug);
    if detail {
        events::set_auto(false)?;
    }
    DETAIL.set(detail);
    s.slug = slug.into();
    let layout = if detail {
        LAYOUTS.with(|cell| cell.borrow().get(slug).cloned())
    } else {
        None
    };
    let layout = layout.unwrap_or_else(|| Layout {
        variant: catalog::variants(slug).first().map_or("", |v| v.0).into(),
        spacing: 100,
        settings: Default::default(),
    });
    s.variant = layout.variant;
    s.spacing = layout.spacing;
    s.settings = layout.settings;
    hidden("catalog-view", detail)?;
    hidden("detail-view", !detail)?;
    let stage = el("stage-shell")?;
    el(if detail { "detail-mount" } else { "hero-mount" })?.append_child(&stage)?;
    toggle_class(&stage, "overview-stage", !detail)?;
    if !detail {
        controls::set_viewport("auto")?;
    }
    if detail {
        text("chart-title", kind.name)?;
        text("chart-category", kind.category)?;
        text("chart-description", kind.description)?;
        hidden("map-note", !matches!(slug, "choropleth" | "geo-map"))?;
        controls::set_data_editable(catalog::supports_custom_data(slug))?;
        shell::configure(slug, &s.variant, &s.settings, &s.theme)?;
        controls::input("plot-spacing")?.set_value(&s.spacing.to_string());
        text("spacing-value", &format!("{}%", s.spacing))?;
    } else {
        navigation::previews(&s.theme)?;
    }
    tab("chart")?;
    mount(&s)?;
    if entering && s.animate && !reduced() {
        crate::replay_entrance()?;
    }
    navigation::selected(detail.then_some(slug), push)?;
    let status_text = if detail {
        let marks = crate::OWNER.with(|cell| {
            cell.borrow()
                .as_ref()
                .map_or(0, |owner| owner.sample.borrow().scene.marks.len())
        });
        format!(
            "{}: {} marks, rendered in {:.1} ms",
            kind.name,
            marks,
            crate::last_render_ms()
        )
    } else {
        "Explore the chart collection".into()
    };
    text("status", &status_text)?;
    if detail {
        window().scroll_to_with_x_and_y(0., 0.);
    }
    Ok(())
}

pub(crate) fn apply_query(slug: &str, raw_query: &str) -> Result {
    let mut variant = catalog::variants(slug)
        .first()
        .map_or("", |v| v.0)
        .to_owned();
    let mut spacing: u32 = 100;
    let mut settings = catalog::Settings::default();
    let valid_controls = catalog::control_groups(slug);
    for pair in raw_query.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let key = js_sys::decode_uri_component(k)
            .map(String::from)
            .unwrap_or_else(|_| k.to_owned());
        let val = js_sys::decode_uri_component(v)
            .map(String::from)
            .unwrap_or_else(|_| v.to_owned());
        match key.as_str() {
            "variant"
                if catalog::variants(slug)
                    .iter()
                    .any(|(choice, _)| *choice == val) =>
            {
                variant = val;
            }
            "spacing" => {
                if let Ok(parsed) = val.parse::<u32>() {
                    spacing = parsed.clamp(50, 150);
                }
            }
            "renderer" if matches!(val.as_str(), "svg" | "canvas") => {
                crate::SELECTION.with(|s| s.borrow_mut().renderer = val);
            }
            "theme" if matches!(val.as_str(), "light" | "dark") => {
                controls::apply_theme(&val)?;
                crate::SELECTION.with(|s| s.borrow_mut().theme = val);
            }
            "preset" if crate::spring(&val).is_ok() => {
                crate::SELECTION.with(|s| s.borrow_mut().preset = val.clone());
                if !val.starts_with("custom/") {
                    shell::set_spring_preset(&val);
                }
            }
            "seed" => {
                if let Ok(seed) = val.parse::<u32>() {
                    crate::SEEDS.with(|seeds| seeds.borrow_mut().insert(slug.to_owned(), seed));
                }
            }
            other => {
                if valid_controls.iter().any(|(_, entries)| {
                    entries.iter().any(|c| {
                        c.key == other && c.choices.iter().any(|(choice, _)| *choice == val)
                    })
                }) {
                    settings.0.insert(key, val);
                }
            }
        }
    }
    LAYOUTS.with(|cell| {
        cell.borrow_mut().insert(
            slug.to_owned(),
            Layout {
                variant,
                spacing,
                settings,
            },
        );
    });
    Ok(())
}

#[wasm_bindgen]
pub fn open_chart(slug: &str) -> Result {
    navigate(Some(slug), true)
}
#[wasm_bindgen]
pub fn open_gallery() -> Result {
    navigate(None, true)
}
#[wasm_bindgen]
pub fn pause_updates() -> Result {
    events::set_auto(false)
}
#[wasm_bindgen]
pub fn shuffle_data() -> Result {
    crate::next_dataset()?;
    panels()?;
    sync()
}

#[wasm_bindgen]
pub fn start_showcase() -> Result {
    shell::mount(el("showcase")?)?;
    navigation::install()?;
    events::install()?;
    navigation::route()?;
    toggle_class(&el("status")?, "ready", true)?;
    if !DETAIL.get() && !reduced() {
        events::start_home_updates()?;
    }
    Ok(())
}
