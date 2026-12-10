//! Reusable browser host lifecycle guards: event listeners, RAF slots, and ResizeObserver.
//! Each chart owner retains its own queue coalescing, error handling, and dispatch timing.
use std::cell::{Cell, RefCell};

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{AddEventListenerOptions, Element, Event, EventTarget, ResizeObserver, Window};

use super::host;
use crate::Result;

/// Drop-safe DOM event listener guard.
pub(super) struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn FnMut(Event)>,
}

impl Listener {
    pub(super) fn attach_non_passive(
        target: EventTarget,
        name: &'static str,
        callback: Closure<dyn FnMut(Event)>,
    ) -> Result<Self> {
        let options = AddEventListenerOptions::new();
        options.set_passive(false);
        target
            .add_event_listener_with_callback_and_add_event_listener_options(
                name,
                callback.as_ref().unchecked_ref(),
                &options,
            )
            .map_err(host)?;
        Ok(Self {
            target,
            name,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.name, self.callback.as_ref().unchecked_ref());
    }
}

/// Drop-safe ResizeObserver guard.
pub(super) struct ResizeGuard {
    observer: ResizeObserver,
    _callback: Closure<dyn FnMut()>,
}

impl ResizeGuard {
    pub(super) fn observe(target: &Element, callback: impl FnMut() + 'static) -> Result<Self> {
        let callback = Closure::<dyn FnMut()>::new(callback);
        let observer = ResizeObserver::new(callback.as_ref().unchecked_ref()).map_err(host)?;
        observer.observe(target);
        Ok(Self {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for ResizeGuard {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Reusable `requestAnimationFrame` slot owning a single pending ticket and callback closure.
pub(super) struct RafSlot {
    ticket: Cell<Option<i32>>,
    callback: RefCell<Option<super::RafCallback>>,
}

impl Default for RafSlot {
    fn default() -> Self {
        Self::new()
    }
}

impl RafSlot {
    pub(super) const fn new() -> Self {
        Self {
            ticket: Cell::new(None),
            callback: RefCell::new(None),
        }
    }

    pub(super) fn set_callback(&self, callback: super::RafCallback) {
        *self.callback.borrow_mut() = Some(callback);
    }

    pub(super) fn take_ticket(&self) -> Option<i32> {
        self.ticket.take()
    }

    pub(super) fn schedule(&self, window: &Window) -> Result<()> {
        if self.ticket.get().is_some() {
            return Ok(());
        }
        let callback = self.callback.borrow();
        let Some(callback) = callback.as_ref() else {
            return Ok(());
        };
        let ticket = window
            .request_animation_frame(callback.as_ref().unchecked_ref())
            .map_err(host)?;
        self.ticket.set(Some(ticket));
        Ok(())
    }

    pub(super) fn cancel_checked(&self, window: &Window) -> Result<()> {
        if let Some(ticket) = self.ticket.take() {
            window.cancel_animation_frame(ticket).map_err(host)?;
        }
        Ok(())
    }

    pub(super) fn cancel_and_clear(&self, window: &Window) {
        if let Some(ticket) = self.ticket.take() {
            let _ = window.cancel_animation_frame(ticket);
        }
        self.callback.borrow_mut().take();
    }
}
