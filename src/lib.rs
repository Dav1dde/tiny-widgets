#![no_std]
#![feature(generic_const_exprs)]
#![feature(associated_const_equality)]
#![allow(incomplete_features)]

#[cfg(test)]
extern crate std;

pub mod canvas;
pub mod widgets;

pub use self::canvas::{Canvas, CanvasExt};
pub use self::widgets::Widget;

pub type Pixel = Option<char>;
