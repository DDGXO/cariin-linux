use super::template::UI_HTML;

pub fn html_for_role(role: &str) -> String {
    UI_HTML.replace("__ROLE__", &format!("\"{role}\""))
}
