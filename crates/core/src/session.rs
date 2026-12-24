//! One screen and one pointer, used together: look at the screen, then act on what was seen.

use crate::command::Command;
use crate::desktop::{DesktopError, Input, Screen};
use crate::error::Error;
use crate::executor::{Executor, Mode, Step};
use crate::frame::Frame;
use crate::gate::Danger;
use crate::geometry::{FrameMap, Point, Scale};

/// The widest picture of the screen that is looked at. Commands point at its pixels.
pub const FRAME_WIDTH: u32 = 1280;

pub struct Session<S, I> {
    screen: S,
    executor: Executor<I>,
    /// The last frame looked at: the one a command's places are on.
    map: Option<FrameMap>,
    scale: Scale,
}

impl<S: Screen, I: Input> Session<S, I> {
    pub fn new(screen: S, executor: Executor<I>) -> Self {
        Self {
            screen,
            executor,
            map: None,
            scale: Scale::default(),
        }
    }

    /// What the places of the commands that follow count. Pixels, until this says otherwise.
    pub fn set_scale(&mut self, scale: Scale) {
        self.scale = scale;
    }

    /// The last frame, divided into places on the scale in use.
    fn places(&self) -> Option<FrameMap> {
        self.map.map(|map| FrameMap {
            frame: self.scale.places(map.frame),
            ..map
        })
    }

    pub fn mode(&self) -> Mode {
        self.executor.mode()
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.executor.set_mode(mode);
    }

    /// A picture of the main display, at most `max_width` wide. Commands that follow point at
    /// places on this picture.
    pub fn look(&mut self, max_width: u32) -> Result<Frame, Error> {
        let displays = self.screen.displays()?;
        let display = displays
            .iter()
            .find(|display| display.primary)
            .or(displays.first())
            .ok_or(DesktopError::NoDisplay)?;
        let frame = self.screen.capture(display)?.fit_width(max_width);
        self.map = Some(FrameMap {
            frame: frame.size(),
            display: frame.display(),
        });
        self.executor.forget_controls();
        Ok(frame)
    }

    /// A fresh picture without changing the frame that the current commands point at.
    pub fn peek(&self, max_width: u32) -> Result<Frame, Error> {
        let displays = self.screen.displays()?;
        let display = displays
            .iter()
            .find(|display| display.primary)
            .or(displays.first())
            .ok_or(DesktopError::NoDisplay)?;
        Ok(self.screen.capture(display)?.fit_width(max_width))
    }

    /// The controls of the window in front, one a line, with their places on the last picture.
    /// Commands that follow can name them by number. Empty when they cannot be read.
    pub fn list_controls(&mut self) -> String {
        match self.places() {
            Some(map) => self.executor.list_controls(&map),
            None => String::new(),
        }
    }

    /// Where the pointer is now, in the display's units.
    pub fn pointer(&mut self) -> Result<Point, Error> {
        self.executor.pointer()
    }

    /// Where a command line would act, without acting.
    pub fn plan(&self, line: &str) -> Result<Step, Error> {
        let command: Command = line.parse()?;
        self.executor.plan(&command, self.places().as_ref())
    }

    /// What is risky about a command line as things are now, or nothing when the person need not be
    /// asked. Never anything in dry-run, which touches nothing.
    pub fn weigh(&mut self, line: &str) -> Result<Option<Danger>, Error> {
        let command: Command = line.parse()?;
        self.executor.weigh(&command, self.places().as_ref())
    }

    /// Gives the keyboard back to the window it was in before the person answered in opendive's. Whether
    /// opendive no longer has it.
    pub fn give_back(&mut self) -> bool {
        self.executor.give_back()
    }

    /// Carries a command line out, or in dry-run only says where it would act.
    pub fn act(&mut self, line: &str) -> Result<Step, Error> {
        let command: Command = line.parse()?;
        self.executor.run(&command, self.places().as_ref())
    }
}
