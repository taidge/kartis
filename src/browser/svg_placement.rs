//! Reversible DOM changes shared by the Funnel and Waffle SVG hosts.
//! Keep the undo log until the owner adopts the stage and publishes its frame.
use super::*;

pub(super) const SVG_NS: &str = "http://www.w3.org/2000/svg";
pub(super) const XHTML_NS: &str = "http://www.w3.org/1999/xhtml";
pub(super) fn svg_node(document: &web_sys::Document, name: &str) -> Result<Element> {
    document.create_element_ns(Some(SVG_NS), name).map_err(host)
}
pub(super) fn attr(node: &Element, name: &str, value: &str) -> Result<()> {
    node.set_attribute(name, value).map_err(host)
}
fn css(node: &Element, name: &str, value: &str) -> Result<()> {
    let style = web_sys::js_sys::Reflect::get(node, &"style".into())
        .map_err(host)?
        .dyn_into::<web_sys::CssStyleDeclaration>()
        .map_err(host)?;
    style.set_property(name, value).map_err(host)
}
fn restore(node: &Element, name: &str, value: Option<&str>) -> Result<()> {
    match value {
        Some(value) => attr(node, name, value),
        None => node.remove_attribute(name).map_err(host),
    }
}
pub(super) struct Shell(pub(super) Element);
impl Drop for Shell {
    fn drop(&mut self) {
        self.0.remove();
    }
}
struct Move {
    node: Element,
    parent: Option<web_sys::Node>,
    next: Option<web_sys::Node>,
}
pub(super) struct Journal {
    moves: Vec<Move>,
    attributes: Vec<(Element, String, Option<String>)>,
    focus: Option<Element>,
    leaves: Vec<LeafJournal>,
}
pub(super) type LeafKey = (String, String, String);
pub(super) struct NativeReuse {
    pub(super) node: Element,
    pub(super) desired: Element,
}
struct LeafJournal {
    node: Element,
    parent: Option<web_sys::Node>,
    next: Option<web_sys::Node>,
    attributes: BTreeMap<String, String>,
    children: Vec<web_sys::Node>,
}
fn leaf_attributes(node: &Element) -> Result<BTreeMap<String, String>> {
    node.get_attribute_names()
        .iter()
        .map(|name| {
            let name = name
                .as_string()
                .ok_or_else(|| ChartError("SVG native attribute name invalid".into()))?;
            let value = node
                .get_attribute(&name)
                .ok_or_else(|| ChartError("SVG native attribute disappeared".into()))?;
            Ok((name, value))
        })
        .collect()
}
fn copy_attributes(node: &Element, desired: &BTreeMap<String, String>) -> Result<()> {
    for name in leaf_attributes(node)?.keys() {
        if !desired.contains_key(name) {
            node.remove_attribute(name).map_err(host)?;
        }
    }
    for (name, value) in desired {
        if node.get_attribute(name).as_ref() != Some(value) {
            attr(node, name, value)?;
        }
    }
    Ok(())
}
fn replace_children(node: &Element, children: &[web_sys::Node]) -> Result<()> {
    while let Some(child) = node.first_child() {
        node.remove_child(&child).map_err(host)?;
    }
    for child in children {
        node.append_child(child).map_err(host)?;
    }
    Ok(())
}
pub(super) fn native_leaves(node: &Element, paths: &mut Vec<Element>, texts: &mut Vec<Element>) {
    if node.local_name() == "path" && node.has_attribute("data-id") {
        paths.push(node.clone());
    }
    if node.local_name() == "text" {
        texts.push(node.clone());
    }
    let mut child = node.first_element_child();
    while let Some(node) = child {
        child = node.next_element_sibling();
        native_leaves(&node, paths, texts);
    }
}
fn restore_native_focus(element: &Element) -> Result<()> {
    if let Some(html) = element.dyn_ref::<HtmlElement>() {
        return restore_dom_focus(html);
    }
    if !element.is_connected()
        || element
            .owner_document()
            .and_then(|d| super::deep_active_element(&d))
            .is_some_and(|active| active.is_same_node(Some(element.as_ref())))
    {
        return Ok(());
    }
    let options = web_sys::js_sys::Object::new();
    web_sys::js_sys::Reflect::set(&options, &"preventScroll".into(), &true.into()).map_err(host)?;
    let focus = web_sys::js_sys::Reflect::get(element, &"focus".into())
        .map_err(host)?
        .dyn_into::<web_sys::js_sys::Function>()
        .map_err(host)?;
    focus.call1(element, &options).map_err(host)?;
    Ok(())
}

pub(super) struct Placement<'a> {
    pub content: &'a HtmlElement,
    pub shell: &'a Element,
    pub previous: Option<Element>,
    pub state_attribute: &'static str,
    pub carriers: &'a [(Element, Element)],
    pub reuse: &'a [NativeReuse],
}

impl Placement<'_> {
    pub fn place<'a>(
        self,
        journal: &RefCell<Option<Journal>>,
        layers: impl Iterator<Item = (&'a Element, &'a HtmlElement, &'a HtmlElement)>,
        pose_layers: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let moves = self
            .carriers
            .iter()
            .map(|(_, node)| Move {
                node: node.clone(),
                parent: node.parent_node(),
                next: node.next_sibling(),
            })
            .collect();
        let mut attributes = vec![
            (
                self.shell.clone(),
                "style".into(),
                self.shell.get_attribute("style"),
            ),
            (
                self.shell.clone(),
                self.state_attribute.into(),
                self.shell.get_attribute(self.state_attribute),
            ),
        ];
        if let Some(previous) = &self.previous {
            attributes.push((
                previous.clone(),
                "style".into(),
                previous.get_attribute("style"),
            ));
        }
        for (carrier, clip, root) in layers {
            for name in ["x", "y", "width", "height", "style"] {
                attributes.push((carrier.clone(), name.into(), carrier.get_attribute(name)));
            }
            for node in [clip, root] {
                for name in ["style", "inert"] {
                    attributes.push((node.clone().into(), name.into(), node.get_attribute(name)));
                }
            }
        }
        let focus = self
            .content
            .owner_document()
            .and_then(|d| super::deep_active_element(&d))
            .filter(|active| self.content.contains(Some(active.as_ref())));
        *journal.borrow_mut() = Some(Journal {
            moves,
            attributes,
            focus: focus.clone(),
            leaves: Vec::new(),
        });
        for reuse in self.reuse {
            let mut children = Vec::new();
            let mut child = reuse.node.first_child();
            while let Some(node) = child {
                child = node.next_sibling();
                children.push(node);
            }
            journal
                .borrow_mut()
                .as_mut()
                .expect("placed journal")
                .leaves
                .push(LeafJournal {
                    node: reuse.node.clone(),
                    parent: reuse.node.parent_node(),
                    next: reuse.node.next_sibling(),
                    attributes: leaf_attributes(&reuse.node)?,
                    children,
                });
            copy_attributes(&reuse.node, &leaf_attributes(&reuse.desired)?)?;
            let mut desired_children = Vec::new();
            let mut child = reuse.desired.first_child();
            while let Some(node) = child {
                child = node.next_sibling();
                desired_children.push(node.clone_node_with_deep(true).map_err(host)?);
            }
            replace_children(&reuse.node, &desired_children)?;
            let parent = reuse
                .desired
                .parent_node()
                .ok_or_else(|| ChartError("SVG desired native leaf disconnected".into()))?;
            parent
                .insert_before(&reuse.node, Some(reuse.desired.as_ref()))
                .map_err(host)?;
            parent.remove_child(&reuse.desired).map_err(host)?;
        }
        for (parent, carrier) in self.carriers {
            parent.append_child(carrier).map_err(host)?;
        }
        pose_layers()?;
        if let Some(previous) = &self.previous {
            css(previous, "visibility", "hidden")?;
            css(previous, "opacity", "0")?;
        }
        css(self.shell, "visibility", "visible")?;
        css(self.shell, "opacity", "1")?;
        attr(self.shell, self.state_attribute, "placed")?;
        // Successful replacement must not refocus a superseded child. Its
        // identity is still journaled for a later pre-adoption rollback.
        if let Some(focus) = focus
            && (self
                .carriers
                .iter()
                .any(|(_, carrier)| carrier.contains(Some(focus.as_ref())))
                || self
                    .reuse
                    .iter()
                    .any(|reuse| reuse.node.is_same_node(Some(focus.as_ref()))))
        {
            restore_native_focus(&focus)?;
        }
        Ok(())
    }
}

impl Journal {
    pub fn rollback(self) -> Result<()> {
        let mut errors = Vec::new();
        for leaf in self.leaves.into_iter().rev() {
            let restored = (|| {
                match leaf.parent {
                    Some(parent) => {
                        parent
                            .insert_before(&leaf.node, leaf.next.as_ref())
                            .map_err(host)?;
                    }
                    None => leaf.node.remove(),
                }
                copy_attributes(&leaf.node, &leaf.attributes)?;
                replace_children(&leaf.node, &leaf.children)
            })();
            if let Err(error) = restored {
                errors.push(error.0);
            }
        }
        for movement in self.moves.into_iter().rev() {
            let result = match movement.parent {
                Some(parent) => parent
                    .insert_before(&movement.node, movement.next.as_ref())
                    .map(|_| ())
                    .map_err(host),
                None => {
                    movement.node.remove();
                    Ok(())
                }
            };
            if let Err(error) = result {
                errors.push(error.0);
            }
        }
        for (node, name, value) in self.attributes {
            if let Err(error) = restore(&node, &name, value.as_deref()) {
                errors.push(error.0);
            }
        }
        if let Some(focus) = self.focus
            && let Err(error) = restore_native_focus(&focus)
        {
            errors.push(error.0);
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(ChartError(errors.join("; ")))
        }
    }
}
