use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    Blob, BlobPropertyBag, CanvasRenderingContext2d, HtmlAnchorElement, HtmlCanvasElement,
    HtmlImageElement, HtmlInputElement, HtmlTextAreaElement, Url,
};

use super::*;

pub(super) fn input(id: &str) -> Result<HtmlInputElement> {
    el(id)?.dyn_into().map_err(Into::into)
}
pub(crate) fn change_variant(variant: String) -> Result {
    layout(variant, selection().settings)
}

pub(crate) fn change_setting(control: &catalog::Control, value: String) -> Result {
    let current = selection();
    let mut settings = current.settings;
    if value == control.choices[0].0 {
        settings.0.remove(control.key);
    } else {
        settings.0.insert(control.key.into(), value);
    }
    if matches!(control.key, "palette" | "highColor") {
        shell::update_swatches(&current.slug, &settings, &current.theme)?;
    }
    layout(current.variant, settings)
}

fn layout(variant: String, settings: catalog::Settings) -> Result {
    let spacing = input("plot-spacing")?.value().parse::<u32>().map_err(js)?;
    crate::configure_chart(
        &serde_json::json!([variant, settings.0]).to_string(),
        spacing,
        input("bump-width")?.value_as_number(),
        input("bump-labels")?.checked(),
    )?;
    LAYOUTS.with(|cell| {
        cell.borrow_mut().insert(
            selection().slug,
            Layout {
                variant,
                spacing,
                settings,
            },
        )
    });
    text("spacing-value", &format!("{spacing}%"))?;
    events::fit_controls()?;
    panels()?;
    sync()
}
pub(crate) fn change_spring(value: String) -> Result {
    let mut preset = value.clone();
    let stiffness = input("spring-stiffness")?;
    let damping = input("spring-damping")?;
    if preset == "custom" {
        preset = format!("custom/{}/{}", stiffness.value(), damping.value());
    } else {
        let spring = crate::spring(&preset).map_err(js)?;
        stiffness.set_value(&spring.stiffness.to_string());
        damping.set_value(&spring.damping.to_string());
    }
    text("stiffness-value", &stiffness.value())?;
    text("damping-value", &damping.value())?;
    crate::configure_motion(selection().animate, &preset)?;
    shell::set_spring_preset(&value);
    sync()
}
pub(super) fn change(node: &Element) -> Result {
    match node.id().as_str() {
        "animation-enabled" => {
            crate::configure_motion(input("animation-enabled")?.checked(), &selection().preset)?;
            sync()
        }
        "spring-stiffness" | "spring-damping" => change_spring("custom".into()),
        "plot-spacing" | "bump-width" | "bump-labels" => {
            let current = selection();
            layout(current.variant, current.settings)
        }
        _ => Ok(()),
    }
}
pub(super) fn range(id: &str) -> Result {
    let (output, unit) = match id {
        "spring-stiffness" => ("stiffness-value", ""),
        "spring-damping" => ("damping-value", ""),
        "plot-spacing" => ("spacing-value", "%"),
        "bump-width" => ("width-value", " px"),
        _ => return Ok(()),
    };
    text(output, &format!("{}{unit}", input(id)?.value()))
}
pub(super) fn apply_theme(theme: &str) -> Result {
    let root = document()
        .document_element()
        .ok_or_else(|| js("Missing document root"))?;
    attr(&root, "data-theme", theme)?;
    if let Some(meta) = document().query_selector("meta[name=theme-color]")? {
        attr(
            &meta,
            "content",
            if theme == "dark" {
                "#0d1424"
            } else {
                "#f6f8fc"
            },
        )?;
    }
    let button = el("theme-toggle")?;
    attr(
        &button,
        "aria-pressed",
        if theme == "dark" { "true" } else { "false" },
    )?;
    attr(
        &button,
        "aria-label",
        if theme == "dark" {
            "Switch to light theme"
        } else {
            "Switch to dark theme"
        },
    )?;
    Ok(())
}

fn theme() -> Result {
    let theme = if selection().theme == "light" {
        "dark"
    } else {
        "light"
    };
    apply_theme(theme)?;
    if !DETAIL.get() {
        navigation::previews(theme)?;
    }
    crate::configure_theme(theme)?;
    let s = selection();
    shell::retheme_pickers(
        theme,
        &s.preset,
        &s.slug,
        &s.variant,
        &s.settings,
        DETAIL.get(),
    )?;
    sync()
}

pub(super) fn set_data_editable(editable: bool) -> Result {
    hidden("edit-data", !editable)?;
    hidden("data-editor-wrap", true)?;
    hidden("data-output", false)?;
    hidden("data-error", true)?;
    attr(&el("edit-data")?, "aria-expanded", "false")?;
    text("edit-data", "Edit JSON")
}

fn toggle_data_editor() -> Result {
    let opening = html("data-editor-wrap")?.hidden();
    if opening {
        events::set_auto(false)?;
    }
    hidden("data-editor-wrap", !opening)?;
    hidden("data-output", opening)?;
    hidden("data-error", true)?;
    attr(
        &el("edit-data")?,
        "aria-expanded",
        if opening { "true" } else { "false" },
    )?;
    text("edit-data", if opening { "View JSON" } else { "Edit JSON" })?;
    if opening {
        let editor: HtmlTextAreaElement = el("data-editor")?.unchecked_into();
        editor.set_value(&crate::input_json()?);
        editor.focus()?;
    }
    Ok(())
}

fn apply_data_editor() -> Result {
    let editor: HtmlTextAreaElement = el("data-editor")?.unchecked_into();
    match crate::apply_custom_json(&editor.value()) {
        Ok(()) => {
            hidden("data-error", true)?;
            editor.set_value(&crate::input_json()?);
            panels()?;
            sync()
        }
        Err(err) => {
            let msg = err.as_string().unwrap_or_else(|| format!("{err:?}"));
            text("data-error", &msg)?;
            hidden("data-error", false)
        }
    }
}

fn reset_data_editor() -> Result {
    crate::reset_custom_json()?;
    hidden("data-error", true)?;
    let editor: HtmlTextAreaElement = el("data-editor")?.unchecked_into();
    editor.set_value(&crate::input_json()?);
    panels()?;
    sync()
}

fn set_code_mode(mode: &str) -> Result {
    CODE_MODE.set(if mode == "glory" { "glory" } else { "core" });
    apply_nodes("[data-code-mode]", |node| {
        attr(
            &node,
            "aria-pressed",
            if node.get_attribute("data-code-mode").as_deref() == Some(CODE_MODE.get()) {
                "true"
            } else {
                "false"
            },
        )
    })?;
    panels()
}

pub(super) fn set_viewport(width: &str) -> Result {
    attr(&el("panel-chart")?, "data-stage-width", width)?;
    apply_nodes("[data-viewport]", |node| {
        attr(
            &node,
            "aria-pressed",
            if node.get_attribute("data-viewport").as_deref() == Some(width) {
                "true"
            } else {
                "false"
            },
        )
    })
}

fn trigger_download(href: &str, filename: &str) -> Result {
    let link: HtmlAnchorElement = document().create_element("a")?.unchecked_into();
    link.set_href(href);
    link.set_download(filename);
    link.click();
    Ok(())
}

fn download() -> Result {
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(&crate::export_svg()?));
    let options = BlobPropertyBag::new();
    options.set_type("image/svg+xml");
    let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    trigger_download(&url, &format!("kartis-{}.svg", selection().slug))?;
    events::later(1000, move || Url::revoke_object_url(&url))
}

fn download_png() -> Result {
    let s = selection();
    let filename = format!("kartis-{}.png", s.slug);
    if s.renderer == "canvas"
        && let Some(canvas_node) =
            document().query_selector("#chart-stage .kartis-surface > canvas")?
    {
        let canvas: HtmlCanvasElement = canvas_node.unchecked_into();
        let data_url = canvas.to_data_url_with_type("image/png")?;
        return trigger_download(&data_url, &filename);
    }
    let svg = crate::export_svg()?;
    let rect = el("chart-stage")?.get_bounding_client_rect();
    let width = rect.width().max(640.);
    let height = (rect.height() - 54.).max(360.);
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(&svg));
    let options = BlobPropertyBag::new();
    options.set_type("image/svg+xml;charset=utf-8");
    let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let img = HtmlImageElement::new()?;
    let img_clone = img.clone();
    let url_clone = url.clone();
    let onload = Closure::once_into_js(move || {
        let result = (|| -> Result {
            let scale = 2.0;
            let canvas: HtmlCanvasElement = document().create_element("canvas")?.unchecked_into();
            canvas.set_width((width * scale).round() as u32);
            canvas.set_height((height * scale).round() as u32);
            if let Some(ctx) = canvas.get_context("2d")? {
                let ctx: CanvasRenderingContext2d = ctx.unchecked_into();
                ctx.scale(scale, scale)?;
                ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    &img_clone, 0.0, 0.0, width, height,
                )?;
                let png = canvas.to_data_url_with_type("image/png")?;
                trigger_download(&png, &filename)?;
            }
            Url::revoke_object_url(&url_clone)
        })();
        if let Err(err) = result {
            report(err);
        }
    });
    img.set_onload(Some(onload.unchecked_ref()));
    img.set_src(&url);
    Ok(())
}

fn copy_feedback(
    id: &'static str,
    payload: String,
    done_label: &'static str,
    reset_label: &'static str,
) -> Result {
    let task = window().navigator().clipboard().write_text(&payload);
    spawn_local(async move {
        if JsFuture::from(task).await.is_ok() {
            let _ = el(id).and_then(|node| attr(&node, "data-copied", "true"));
            let _ = text(id, done_label);
            let _ = events::later(1400, move || {
                let _ = attr(&el(id)?, "data-copied", "false");
                text(id, reset_label)
            });
        }
    });
    Ok(())
}

fn share_link() -> Result {
    let s = selection();
    let loc = window().location();
    let base = format!("{}{}{}", loc.origin()?, loc.pathname()?, loc.search()?);
    let mut params = Vec::new();
    let enc = |v: &str| String::from(js_sys::encode_uri_component(v));
    if !s.variant.is_empty() {
        params.push(format!("variant={}", enc(&s.variant)));
    }
    if s.spacing != 100 {
        params.push(format!("spacing={}", s.spacing));
    }
    if s.renderer != "svg" {
        params.push(format!("renderer={}", enc(&s.renderer)));
    }
    if s.theme != "light" {
        params.push(format!("theme={}", enc(&s.theme)));
    }
    if s.preset != "default" {
        params.push(format!("preset={}", enc(&s.preset)));
    }
    if s.seed != 0 {
        params.push(format!("seed={}", s.seed));
    }
    for (k, v) in &s.settings.0 {
        params.push(format!("{}={}", enc(k), enc(v)));
    }
    let query = if params.is_empty() {
        String::new()
    } else {
        format!("?{}", params.join("&"))
    };
    let share_url = format!("{base}#chart/{}{query}", enc(&s.slug));
    copy_feedback("share-link", share_url, "✓ Link copied", "Copy share link")
}
fn copy(panel: &'static str) -> Result {
    let value = el(&format!("{panel}-output"))?
        .text_content()
        .unwrap_or_default();
    let task = window().navigator().clipboard().write_text(&value);
    spawn_local(async move {
        let id = format!("copy-{panel}");
        if JsFuture::from(task).await.is_ok() {
            let _ = text(&id, "Copied");
            let _ = events::later(1200, move || text(&id, "Copy"));
        } else {
            let _ = text(&id, "Select text to copy");
        }
    });
    Ok(())
}
pub(super) fn click(node: &Element, event: &web_sys::Event) -> Result {
    let jump_target = match node.id().as_str() {
        "skip-to-main" => Some("main"),
        "browse-collection" => Some("collection"),
        "jump-settings" => Some("chart-settings"),
        "jump-preview" => Some("detail-mount"),
        _ => None,
    };
    if let Some(id) = jump_target {
        event.prevent_default();
        let section = html(id)?;
        section.set_tab_index(-1);
        section.focus()?;
        section.scroll_into_view();
        return Ok(());
    }
    if let Some(name) = node.get_attribute("data-tab") {
        return tab(&name);
    }
    if let Some(mode) = node.get_attribute("data-renderer") {
        let mut s = selection();
        if s.renderer != mode {
            s.renderer = mode;
            mount(&s)?;
        }
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        return node
            .unchecked_ref::<HtmlElement>()
            .focus_with_options(&options);
    }
    if let Some(width) = node.get_attribute("data-viewport") {
        set_viewport(&width)?;
        return mount(&selection());
    }
    if let Some(mode) = node.get_attribute("data-code-mode") {
        return set_code_mode(&mode);
    }
    if node.class_list().contains("group-toggle") {
        if let Some(fieldset) = node.closest("fieldset")? {
            let collapsed = fieldset.get_attribute("data-collapsed").as_deref() == Some("true");
            let next = !collapsed;
            attr(
                &fieldset,
                "data-collapsed",
                if next { "true" } else { "false" },
            )?;
            attr(node, "aria-expanded", if next { "false" } else { "true" })?;
            let title = node.text_content().unwrap_or_default();
            let base = title.trim_end_matches([' ', '▾', '▸']);
            node.set_text_content(Some(&format!("{base} {}", if next { "▸" } else { "▾" })));
        }
        return Ok(());
    }
    match node.id().as_str() {
        "new-data" => {
            shuffle_data()?;
            hidden("data-error", true)?;
            if !html("data-editor-wrap")?.hidden() {
                let editor: HtmlTextAreaElement = el("data-editor")?.unchecked_into();
                editor.set_value(&crate::input_json()?);
            }
            Ok(())
        }
        "edit-data" => toggle_data_editor(),
        "apply-data" => apply_data_editor(),
        "reset-data" => reset_data_editor(),
        "auto-demo" => events::set_auto(!AUTO.get()),
        "replay-entrance" => {
            crate::replay_entrance()?;
            sync()
        }
        "theme-toggle" | "theme-setting" => theme(),
        "download-svg" => download(),
        "download-png" => download_png(),
        "share-link" => share_link(),
        "copy-install" => copy_feedback(
            "copy-install",
            "cargo add kartis".into(),
            "Copied!",
            "cargo add kartis",
        ),
        "copy-code" => copy("code"),
        "copy-data" => copy("data"),
        _ => Ok(()),
    }
}
