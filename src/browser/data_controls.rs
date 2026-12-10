use super::*;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum ControlKey {
    Datum(String),
    Legend(String),
}

#[derive(PartialEq, Eq)]
pub(super) struct Control {
    pub key: ControlKey,
    pub label: String,
    pub pressed: Option<bool>,
}

struct PublishedControls {
    title: String,
    controls: Vec<Control>,
}

type ControlListener = (&'static str, Closure<dyn Fn(Event)>);

pub(super) struct DataControls {
    root: HtmlElement,
    buttons: RefCell<BTreeMap<ControlKey, HtmlElement>>,
    published: RefCell<Option<PublishedControls>>,
    listeners: RefCell<Vec<ControlListener>>,
}

impl DataControls {
    pub fn mount(container: &HtmlElement) -> Result<Self> {
        let document = container
            .owner_document()
            .ok_or_else(|| ChartError("Chart document missing".into()))?;
        let style = document.create_element("style").map_err(host)?;
        style.set_text_content(Some(
            ".kartis-data-controls{position:absolute;inset:0;pointer-events:none;z-index:1}\n\
             .kartis-data-controls>button{position:absolute;top:0;left:0;width:1px;height:1px;\
             padding:0;border:0;clip-path:inset(50%);overflow:hidden}\n\
             .kartis-data-controls>button:focus{width:auto;height:auto;max-width:100%;padding:.25em .5em;\
             border:2px solid ButtonText;clip-path:none;overflow-wrap:anywhere;color:ButtonText;\
             background:ButtonFace;outline:2px solid Highlight;outline-offset:2px;pointer-events:auto}",
        ));
        let root: HtmlElement = document
            .create_element("div")
            .map_err(host)?
            .dyn_into()
            .map_err(host)?;
        root.set_class_name("kartis-data-controls");
        root.set_attribute("role", "group").map_err(host)?;
        root.set_tab_index(-1);
        root.set_hidden(true);
        container.append_child(&style).map_err(host)?;
        container.append_child(&root).map_err(host)?;
        Ok(Self {
            root,
            buttons: RefCell::new(BTreeMap::new()),
            published: RefCell::new(None),
            listeners: RefCell::new(Vec::new()),
        })
    }

    pub fn bind(&self, callback: impl Fn(&Event) + 'static) -> Result<()> {
        let callback = Rc::new(callback);
        for name in ["focusin", "focusout", "click"] {
            let callback = callback.clone();
            let listener =
                Closure::wrap(Box::new(move |event: Event| callback(&event)) as Box<dyn Fn(Event)>);
            self.root
                .add_event_listener_with_callback(name, listener.as_ref().unchecked_ref())
                .map_err(host)?;
            self.listeners.borrow_mut().push((name, listener));
        }
        Ok(())
    }

    pub fn key(&self, event: &Event) -> Option<ControlKey> {
        let target = event.target()?.dyn_into::<Element>().ok()?;
        if !self.root.contains(Some(target.as_ref())) {
            return None;
        }
        let key = if let Some(id) = target.get_attribute("data-kartis-datum") {
            ControlKey::Datum(id)
        } else {
            ControlKey::Legend(target.get_attribute("data-kartis-legend")?)
        };
        self.buttons
            .borrow()
            .get(&key)
            .filter(|button| button.is_same_node(Some(target.as_ref())))?;
        Some(key)
    }

    pub fn publish(&self, title: &str, controls: Vec<Control>) -> Result<()> {
        if controls.is_empty() && self.buttons.borrow().is_empty() {
            return Ok(());
        }
        // Motion frames often move paint without changing any keyboard target.
        if self
            .published
            .borrow()
            .as_ref()
            .is_some_and(|last| last.title == title && last.controls == controls)
        {
            return Ok(());
        }
        self.published.take();
        let document = self
            .root
            .owner_document()
            .ok_or_else(|| ChartError("Chart document missing".into()))?;
        let focused = deep_active_element(&document);
        let label = format!("{title} chart controls");
        if self.root.get_attribute("aria-label").as_deref() != Some(&label) {
            self.root
                .set_attribute("aria-label", &label)
                .map_err(host)?;
        }
        let mut buttons = self.buttons.borrow_mut();
        let focused_control = focused
            .as_ref()
            .filter(|node| self.root.contains(Some(node.as_ref())));
        let keys: BTreeSet<_> = controls.iter().map(|control| &control.key).collect();
        buttons.retain(|key, button| {
            let keep = keys.contains(key);
            if !keep {
                button.remove();
            }
            keep
        });
        let mut next = self.root.first_element_child();
        for control in &controls {
            let node = match buttons.entry(control.key.clone()) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    let node: HtmlElement = document
                        .create_element("button")
                        .map_err(host)?
                        .dyn_into()
                        .map_err(host)?;
                    node.set_attribute("type", "button").map_err(host)?;
                    let (attribute, id) = match &control.key {
                        ControlKey::Datum(id) => ("data-kartis-datum", id),
                        ControlKey::Legend(id) => ("data-kartis-legend", id),
                    };
                    node.set_attribute(attribute, id).map_err(host)?;
                    entry.insert(node)
                }
            };
            if node.text_content().as_deref() != Some(&control.label) {
                node.set_text_content(Some(&control.label));
            }
            if let Some(pressed) = control.pressed {
                let pressed = if pressed { "true" } else { "false" };
                if node.get_attribute("aria-pressed").as_deref() != Some(pressed) {
                    node.set_attribute("aria-pressed", pressed).map_err(host)?;
                }
            }
            if next
                .as_ref()
                .is_some_and(|next| node.is_same_node(Some(next.as_ref())))
            {
                next = node.next_element_sibling();
            } else {
                self.root
                    .insert_before(node.as_ref(), next.as_ref().map(AsRef::as_ref))
                    .map_err(host)?;
            }
        }
        drop(buttons);
        self.root.set_hidden(controls.is_empty());
        if let Some(focused) = focused_control
            && !deep_active_element(&document)
                .is_some_and(|active| active.is_same_node(Some(focused.as_ref())))
        {
            if self.root.contains(Some(focused.as_ref())) {
                focused
                    .unchecked_ref::<HtmlElement>()
                    .focus()
                    .map_err(host)?;
            } else if let Some(parent) = self.root.parent_element() {
                let fallback: HtmlElement = parent.unchecked_into();
                fallback.set_tab_index(-1);
                fallback.focus().map_err(host)?;
            }
        }
        *self.published.borrow_mut() = Some(PublishedControls {
            title: title.into(),
            controls,
        });
        Ok(())
    }

    pub fn stop(&self) {
        for (name, listener) in self.listeners.take() {
            let _ = self
                .root
                .remove_event_listener_with_callback(name, listener.as_ref().unchecked_ref());
        }
    }
}

impl Drop for DataControls {
    fn drop(&mut self) {
        self.stop();
    }
}

pub(super) fn target_center(target: &Element) -> (f64, f64) {
    let rect = target.get_bounding_client_rect();
    (
        rect.left() + rect.width() / 2.,
        rect.top() + rect.height() / 2.,
    )
}
