pub fn packages() -> Vec<String> {
    vec!["openjdk21-jre".into(), "openjdk21-jdk".into(), "maven".into()]
}

pub fn s6_service(run_command: Option<&str>) -> String {
    let cmd = run_command.unwrap_or("java -jar app.jar");
    format!(
        r#"#!/bin/execlineb -P

foreground {{
    if {{ mvn package -DskipTests }}
}}
{}"#,
        cmd
    )
}
