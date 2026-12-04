//! The shell's half of the sleep timer, which lives in `onsa_core::sleep`:
//! finding the player in the application state, and closing Onsa.

use tauri::Manager;

pub use onsa_core::sleep::{Plan, SleepTimer, Status};

use crate::events::Shell;
use crate::player::Player;

impl onsa_core::sleep::Host for Shell {
    type Player = Shell;

    fn player(&self) -> Option<Player> {
        self.0
            .try_state::<Player>()
            .map(|player| player.inner().clone())
    }

    fn quit(&self) {
        self.0.exit(0);
    }
}
