mod player;
mod gui;

use std::error::Error;

use crate::gui::run;

fn main() -> Result<(), Box<dyn Error>> {
    run()
}
