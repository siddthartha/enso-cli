    extern crate core;

    use std::error::Error as StdError;

    pub fn find<'a, T: StdError + 'static>(err: &'a (dyn StdError + 'static)) -> Option<&'a T> {
        let mut err = Some(err);
        while let Some(e) = err {
            if e.is::<T>() {
                return e.downcast_ref()
            }
            err = e.source();
        }
        None
    }
