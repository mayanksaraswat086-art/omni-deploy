pub fn packages() -> Vec<String> {
    vec!["caddy".into()]
}

pub fn s6_service() -> String {
    r#"#!/bin/execlineb -P

caddy file-server --root /app --listen :8080"#.into()
}
