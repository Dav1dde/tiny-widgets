pub mod fill;
pub mod hbox;

use crate::Canvas;

pub use self::fill::Fill;
pub use self::hbox::HBox;

pub trait Widget {
    const WIDTH: usize;
    const HEIGHT: usize;

    fn render(&mut self, canvas: &mut dyn Canvas);
}
