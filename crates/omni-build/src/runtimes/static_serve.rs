pub fn packages() -> Vec<String> {
    vec!["python3".into()]
}

pub fn s6_service() -> String {
    r#"#!/bin/execlineb -P

python3 -m http.server 8080 --directory /app"#.into()
}

pub fn generate_run_script() -> String {
    r#"#!/bin/sh
cd /app
exec python3 -m http.server 8080 --directory /app
"#
    .to_string()
}
