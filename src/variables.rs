use std::collections::HashMap;
use std::path::Path;

/// Replace template variables like {{path}}, {{dir}}, {{name}}, etc.
/// with actual values derived from the given file/folder path.
#[allow(dead_code)]
pub fn substitute(template: &str, file_path: &str) -> String {
    let path = Path::new(file_path);

    let vars = build_variables(path);
    let mut result = template.to_string();

    for (key, value) in &vars {
        let placeholder = format!("{{{{{}}}}}", key);
        result = result.replace(&placeholder, value);
    }

    result
}

/// Build a map of all available template variables from a path.
fn build_variables(path: &Path) -> HashMap<&'static str, String> {
    let mut vars = HashMap::new();

    // {{path}} - full absolute path
    vars.insert("path", path.to_string_lossy().to_string());

    // {{dir}} - parent directory (for files: containing dir; for folders: the folder itself)
    let dir = if path.is_dir() {
        path.to_string_lossy().to_string()
    } else {
        path.parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    };
    vars.insert("dir", dir);

    // {{name}} - file name with extension (e.g., "main.rs")
    vars.insert(
        "name",
        path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
    );

    // {{stem}} - file name without extension (e.g., "main")
    vars.insert(
        "stem",
        path.file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default(),
    );

    // {{ext}} - file extension without dot (e.g., "rs")
    vars.insert(
        "ext",
        path.extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default(),
    );

    // {{parent}} - parent directory name only (e.g., "project")
    vars.insert(
        "parent",
        path.parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
    );

    vars
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substitute_file() {
        let result = substitute("echo '{{path}}'", "/Users/alice/project/main.rs");
        assert_eq!(result, "echo '/Users/alice/project/main.rs'");
    }

    #[test]
    fn test_substitute_variables() {
        let template = "{{name}} | {{stem}} | {{ext}} | {{dir}} | {{parent}}";
        let result = substitute(template, "/Users/alice/project/main.rs");
        assert_eq!(
            result,
            "main.rs | main | rs | /Users/alice/project | project"
        );
    }

    #[test]
    fn test_substitute_no_variables() {
        let result = substitute("echo hello", "/some/path");
        assert_eq!(result, "echo hello");
    }
}
