use crate::{Canvas, CanvasExt, Widget};

pub struct HBox<const WIDTH: usize, const HEIGHT: usize, T> {
    inner: T,
}

impl<const WIDTH: usize, const HEIGHT: usize, T> HBox<WIDTH, HEIGHT, T> {
    pub fn new(inner: T) -> Self {
        Self { inner }
    }
}

macro_rules! impl_hbox {
    ($($t:ident),*) => {
        impl<const WIDTH: usize, const HEIGHT: usize, $($t,)*> Widget for HBox<WIDTH, HEIGHT, ($($t,)*)>
        where
            $(
                $t: Widget,
                [(); HEIGHT - $t::HEIGHT]: Sized,
            )*
            [(); WIDTH - $($t::WIDTH-)* 0]: Sized,
        {
            const WIDTH: usize = WIDTH;
            const HEIGHT: usize = HEIGHT;

            fn render(&mut self, canvas: &mut dyn Canvas) {
                let mut offset_x = 0;
                let mut canvas = canvas;

                #[allow(non_snake_case)]
                let ($($t),*) = &mut self.inner;

                $(
                    let mut c = canvas.select(offset_x, 0, $t::WIDTH, $t::HEIGHT);
                    $t.render(&mut c);
                    canvas = c.into_inner();
                    offset_x += $t::WIDTH;
                )*

                let _ = canvas;
                let _ = offset_x;
            }
        }
    };
}

impl_hbox!(T1, T2);
impl_hbox!(T1, T2, T3);
impl_hbox!(T1, T2, T3, T4);
impl_hbox!(T1, T2, T3, T4, T5);
impl_hbox!(T1, T2, T3, T4, T5, T6);
impl_hbox!(T1, T2, T3, T4, T5, T6, T7);
impl_hbox!(T1, T2, T3, T4, T5, T6, T7, T8);
impl_hbox!(T1, T2, T3, T4, T5, T6, T7, T8, T9);

#[cfg(test)]
mod tests {
    use crate::widgets::Fill;

    use super::*;

    #[test]
    fn test_basic() {
        let mut w = HBox::<20, 4, _>::new((
            Fill::<1, 4>(Some('-')),
            Fill::<9, 4>(Some('b')),
            Fill::<5, 4>(Some('c')),
            Fill::<5, 4>(Some('d')),
        ));

        let mut canvas = [[None; 20]; 4];
        w.render(&mut canvas);

        let s = (&mut canvas).display();
        insta::assert_snapshot!(s, @r"
        -bbbbbbbbbcccccddddd
        -bbbbbbbbbcccccddddd
        -bbbbbbbbbcccccddddd
        -bbbbbbbbbcccccddddd
        ");
    }
}
