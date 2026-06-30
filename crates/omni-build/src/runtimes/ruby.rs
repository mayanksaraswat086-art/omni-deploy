pub fn packages() -> Vec<String> {
    vec!["ruby".into(), "ruby-dev".into(), "build-base".into()]
}

pub fn s6_service(run_command: Option<&str>) -> String {
    let cmd = run_command.unwrap_or("bundle exec rackup -p 8080");
    format!(
        r#"#!/bin/execlineb -P

foreground {{
    if {{ bundle install }}
}}
{}"#,
        cmd
    )
}
