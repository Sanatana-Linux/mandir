use relm4::gtk::{self, CssProvider};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn compiled_stylesheet_parses_in_gtk4() {
    if gtk::init().is_err() {
        eprintln!("no display; skipping stylesheet parse check");
        return;
    }
    let errors = Rc::new(RefCell::new(Vec::new()));
    let provider = CssProvider::new();
    {
        let errors = errors.clone();
        provider.connect_parsing_error(move |_, section, error| {
            errors
                .borrow_mut()
                .push(format!("{}: {error}", section.to_str()));
        });
    }
    provider.load_from_string(mshell_style::compiled_css());
    let errors = errors.borrow();
    assert!(
        errors.is_empty(),
        "GTK rejected the stylesheet:\n{errors:#?}"
    );
}
