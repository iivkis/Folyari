use std::{io, time::Duration};

use crate::{Event, Screen, diagnostics::SceneInfo};

/// A request from the current scene. Transitions are applied by the engine.
pub enum Transition {
    Stay,
    Switch(Box<dyn Scene>),
    Exit,
}

/// One active scene at a time. A successful enter is paired with an exit on
/// ordinary transitions or runtime errors. A failed enter is not activated.
/// As with other Rust resources, Drop handles scene-owned resources on panic.
pub trait Scene {
    fn enter(&mut self) -> io::Result<()> { Ok(()) }
    fn exit(&mut self) -> io::Result<()> { Ok(()) }
    fn event(&mut self, _event: Event) -> io::Result<Transition> { Ok(Transition::Stay) }
    fn update(&mut self, _delta: Duration) -> io::Result<()> { Ok(()) }
    fn render(&self, screen: &mut Screen<'_, '_>);
    fn diagnostics(&self) -> SceneInfo { SceneInfo::default() }
}

pub(crate) struct SceneManager {
    active: Option<Box<dyn Scene>>,
}

impl SceneManager {
    pub(crate) fn start(mut initial: Box<dyn Scene>) -> io::Result<Self> {
        initial.enter()?;
        Ok(Self { active: Some(initial) })
    }

    pub(crate) fn dispatch(&mut self, event: Event) -> io::Result<bool> {
        let Some(scene) = self.active.as_mut() else { return Ok(false); };
        match scene.event(event)? {
            Transition::Stay => Ok(true),
            Transition::Exit => {
                self.finish()?;
                Ok(false)
            }
            Transition::Switch(mut next) => {
                self.finish()?;
                next.enter()?;
                self.active = Some(next);
                Ok(true)
            }
        }
    }

    pub(crate) fn update(&mut self, delta: Duration) -> io::Result<()> {
        if let Some(scene) = self.active.as_mut() {
            scene.update(delta)?;
        }
        Ok(())
    }

    pub(crate) fn render(&self, screen: &mut Screen<'_, '_>) {
        if let Some(scene) = self.active.as_ref() {
            scene.render(screen);
        }
    }

    pub(crate) fn diagnostics(&self) -> SceneInfo {
        self.active.as_ref().map_or_else(SceneInfo::default, |scene| scene.diagnostics())
    }

    pub(crate) fn finish(&mut self) -> io::Result<()> {
        match self.active.take() {
            Some(mut scene) => scene.exit(),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    use std::{cell::RefCell, rc::Rc};

    type Log = Rc<RefCell<Vec<&'static str>>>;

    struct Probe {
        second: bool,
        log: Log,
    }

    impl Scene for Probe {
        fn enter(&mut self) -> io::Result<()> {
            self.log.borrow_mut().push(if self.second { "enter-b" } else { "enter-a" });
            Ok(())
        }
        fn exit(&mut self) -> io::Result<()> {
            self.log.borrow_mut().push(if self.second { "exit-b" } else { "exit-a" });
            Ok(())
        }
        fn event(&mut self, event: Event) -> io::Result<Transition> {
            if event.is_key(KeyCode::Enter) && !self.second {
                self.log.borrow_mut().push("key-a");
                return Ok(Transition::Switch(Box::new(Self { second: true, log: self.log.clone() })));
            }
            match event {
                Event::Mouse(_) => self.log.borrow_mut().push("mouse-b"),
                Event::Resize { width: 42, height: 12 } => self.log.borrow_mut().push("resize-b"),
                _ if event.is_key(KeyCode::Esc) => return Ok(Transition::Exit),
                _ => {}
            }
            Ok(Transition::Stay)
        }
        fn update(&mut self, delta: Duration) -> io::Result<()> {
            assert_eq!(delta, Duration::from_millis(16));
            self.log.borrow_mut().push("update-b");
            Ok(())
        }
        fn render(&self, _screen: &mut Screen<'_, '_>) {}
    }

    #[test]
    fn transitions_route_events_only_to_active_scene_and_exit_once() -> io::Result<()> {
        let log = Log::default();
        let mut manager = SceneManager::start(Box::new(Probe { second: false, log: log.clone() }))?;
        assert!(manager.dispatch(Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)))?);
        assert!(manager.dispatch(Event::Mouse(MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column: 1, row: 2, modifiers: KeyModifiers::NONE }))?);
        assert!(manager.dispatch(Event::Resize { width: 42, height: 12 })?);
        manager.update(Duration::from_millis(16))?;
        assert!(!manager.dispatch(Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)))?);
        manager.finish()?;
        assert_eq!(*log.borrow(), ["enter-a", "key-a", "exit-a", "enter-b", "mouse-b", "resize-b", "update-b", "exit-b"]);
        Ok(())
    }

    struct FailsEnter;
    impl Scene for FailsEnter {
        fn enter(&mut self) -> io::Result<()> { Err(io::Error::other("enter failed")) }
        fn render(&self, _screen: &mut Screen<'_, '_>) {}
    }

    struct SwitchToFailure(Log);
    impl Scene for SwitchToFailure {
        fn exit(&mut self) -> io::Result<()> { self.0.borrow_mut().push("exit"); Ok(()) }
        fn event(&mut self, _: Event) -> io::Result<Transition> { Ok(Transition::Switch(Box::new(FailsEnter))) }
        fn render(&self, _screen: &mut Screen<'_, '_>) {}
    }

    #[test]
    fn failed_enter_leaves_no_active_scene_and_does_not_double_exit() -> io::Result<()> {
        let log = Log::default();
        let mut manager = SceneManager::start(Box::new(SwitchToFailure(log.clone())))?;
        assert!(manager.dispatch(Event::Resize { width: 1, height: 1 }).is_err());
        assert!(!manager.dispatch(Event::Resize { width: 2, height: 2 })?);
        manager.finish()?;
        assert_eq!(*log.borrow(), ["exit"]);
        Ok(())
    }
}
