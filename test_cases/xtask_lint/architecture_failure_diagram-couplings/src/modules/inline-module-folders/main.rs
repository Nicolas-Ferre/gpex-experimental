mod target;

mod inline {
    mod nested;
}

#[path = "renamed"]
mod other_inline {
    #[path = "any-name.rs"]
    mod nested;
}
