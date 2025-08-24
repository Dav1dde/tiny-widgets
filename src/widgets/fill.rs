use crate::{Canvas, Pixel, Widget};

pub struct Fill<const WIDTH: usize, const HEIGHT: usize>(pub Pixel);

impl<const WIDTH: usize, const HEIGHT: usize> Widget for Fill<WIDTH, HEIGHT> {
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;

    fn render(&mut self, canvas: &mut dyn Canvas) {
        for y in 0..canvas.height() {
            for x in 0..canvas.width() {
                canvas.set_pixel(x, y, self.0);
            }
        }
    }
}
