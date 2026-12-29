mod target;

mod outer {
    mod inner {
        fn function() {
            use crate::target::Item;
        }
    }
}
