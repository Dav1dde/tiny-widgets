use core::fmt::{self, Write};

use crate::Pixel;

pub trait Canvas {
    fn width(&self) -> usize;
    fn height(&self) -> usize;

    fn set_pixel(&mut self, x: usize, y: usize, pixel: Pixel);
}

pub trait CanvasRead: Canvas {
    fn get_pixel(&self, x: usize, y: usize) -> Pixel;
}

impl Canvas for &mut dyn Canvas {
    fn width(&self) -> usize {
        (**self).width()
    }

    fn height(&self) -> usize {
        (**self).height()
    }

    fn set_pixel(&mut self, x: usize, y: usize, pixel: Pixel) {
        (**self).set_pixel(x, y, pixel);
    }
}

impl<const WIDTH: usize, const HEIGHT: usize> Canvas for [[Pixel; WIDTH]; HEIGHT] {
    fn width(&self) -> usize {
        WIDTH
    }

    fn height(&self) -> usize {
        HEIGHT
    }

    fn set_pixel(&mut self, x: usize, y: usize, pixel: Pixel) {
        self[y][x] = pixel;
    }
}

impl<const WIDTH: usize, const HEIGHT: usize> CanvasRead for [[Pixel; WIDTH]; HEIGHT] {
    fn get_pixel(&self, x: usize, y: usize) -> Pixel {
        self[y][x]
    }
}

pub trait CanvasExt: Sized {
    fn select(self, offset_x: usize, offset_y: usize, width: usize, height: usize) -> Select<Self> {
        Select {
            offset_x,
            offset_y,
            width,
            height,
            inner: self,
        }
    }

    fn display(self) -> Display<Self>
    where
        Self: CanvasRead,
    {
        Display(self)
    }
}

impl<T> CanvasExt for T where T: Canvas {}

pub struct Select<T> {
    offset_x: usize,
    offset_y: usize,
    width: usize,
    height: usize,
    inner: T,
}

impl<T> Select<T> {
    pub fn into_inner(self) -> T {
        self.inner
    }
}

impl<T> Canvas for Select<T>
where
    T: Canvas,
{
    fn height(&self) -> usize {
        self.height
    }

    fn width(&self) -> usize {
        self.width
    }

    fn set_pixel(&mut self, x: usize, y: usize, pixel: Pixel) {
        assert!(x < self.width);
        assert!(y < self.height);
        self.inner
            .set_pixel(x + self.offset_x, y + self.offset_y, pixel);
    }
}

pub struct Display<T>(T);

impl<T> Display<T> {
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> fmt::Display for Display<T>
where
    T: CanvasRead,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.0.height() {
            for x in 0..self.0.width() {
                f.write_char(self.0.get_pixel(x, y).unwrap_or(' '))?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    }
}
