use nsh_base::input;
use nsh_core::prelude::*;
use nsh_form::{BindField, field, rules, use_form};

#[derive(Clone, Default, PartialEq)]
struct SignIn {
    email: String,
}

#[component]
pub fn SignInForm() -> impl IntoElement {
    let form = use_form(SignIn::default());
    let email = field!(form, email)
        .rule(rules::required("Enter your email"))
        .rule(rules::email("Not an email"));

    view()
        .child(email.bind(input().placeholder("Email")))
        .child(text(move || email.error().unwrap_or_default()))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .label("Sign in")
                .on_press(move || {
                    form.handle_submit(|values: SignIn| async move {
                        println!("signed in {}", values.email);
                        Ok(())
                    })
                })
                .child(text("Sign in")),
        )
}
