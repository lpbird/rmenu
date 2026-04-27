use anyhow::{Context, Result};
use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use crate::config::{Config, MenuItem, Target};
use crate::platform::Platform;

const RMENU_PREFIX: &str = "rmenu-";

pub struct MacOSPlatform {
    services_dir: PathBuf,
}

impl MacOSPlatform {
    pub fn new() -> Self {
        let home = dirs::home_dir().expect("Could not determine home directory");
        Self {
            services_dir: home.join("Library").join("Services"),
        }
    }

    /// Generate a sanitized workflow name from a menu item name
    fn workflow_name(name: &str) -> String {
        let sanitized = name
            .replace(' ', "_")
            .replace('/', "_")
            .replace('\\', "_")
            .replace(':', "_")
            .replace('"', "")
            .replace('\'', "");
        format!("{}{}", RMENU_PREFIX, sanitized)
    }

    /// Get the full path for a workflow bundle
    fn workflow_path(&self, name: &str) -> PathBuf {
        self.services_dir
            .join(format!("{}.workflow", Self::workflow_name(name)))
    }

    /// Build the shell script that will be executed by the workflow
    fn build_shell_script(item: &MenuItem) -> String {
        let actions = Config::get_effective_action(item);
        let commands = match actions {
            Some(cmds) => cmds,
            None => return "echo 'No action defined'".to_string(),
        };

        let mut script = String::from("#!/bin/bash\n\n");

        // Built-in helper: copy_to_clipboard works reliably in Automator sandbox
        // (pbcopy does NOT work in Automator's environment)
        script.push_str("copy_to_clipboard() {\n");
        script.push_str("  osascript -e \"set the clipboard to \\\"$1\\\"\"\n");
        script.push_str("}\n\n");

        // If there's a filter, add extension checking
        if let Some(ref filter) = item.filter {
            let extensions: Vec<&str> = filter.split(',').map(|s| s.trim().trim_start_matches("*.")).collect();
            script.push_str("# Filter: only process matching file types\n");
            script.push_str("check_extension() {\n");
            script.push_str("  local ext=\"${1##*.}\"\n");
            script.push_str("  case \"$ext\" in\n");
            for ext in &extensions {
                script.push_str(&format!("    {}) return 0 ;;\n", ext));
            }
            script.push_str("    *) return 1 ;;\n");
            script.push_str("  esac\n");
            script.push_str("}\n\n");
        }

        script.push_str("for f in \"$@\"; do\n");

        if item.filter.is_some() {
            script.push_str("  if ! check_extension \"$f\"; then\n");
            script.push_str("    continue\n");
            script.push_str("  fi\n");
        }

        // Set up convenience variables so user commands can reference them simply.
        // These are always available inside the loop.
        script.push_str("  _path=\"$f\"\n");
        script.push_str("  _dir=\"$(dirname \"$f\")\"\n");
        script.push_str("  _name=\"$(basename \"$f\")\"\n");
        script.push_str("  _stem=\"$(basename \"${f%.*}\")\"\n");
        script.push_str("  _ext=\"${f##*.}\"\n");
        script.push_str("  _parent=\"$(basename \"$(dirname \"$f\")\")\"\n");

        // Replace {{var}} with properly quoted shell variable references.
        // All variables are double-quoted to handle spaces/CJK characters in paths.
        for cmd in &commands {
            let shell_cmd = cmd
                // Quoted placeholders → quoted variable (strip user's quotes, add our own)
                .replace("'{{path}}'", "\"$_path\"")
                .replace("\"{{path}}\"", "\"$_path\"")
                .replace("'{{dir}}'", "\"$_dir\"")
                .replace("\"{{dir}}\"", "\"$_dir\"")
                .replace("'{{name}}'", "\"$_name\"")
                .replace("\"{{name}}\"", "\"$_name\"")
                .replace("'{{stem}}'", "\"$_stem\"")
                .replace("\"{{stem}}\"", "\"$_stem\"")
                .replace("'{{ext}}'", "\"$_ext\"")
                .replace("\"{{ext}}\"", "\"$_ext\"")
                .replace("'{{parent}}'", "\"$_parent\"")
                .replace("\"{{parent}}\"", "\"$_parent\"")
                // Bare placeholders → quoted variable
                .replace("{{path}}", "\"$_path\"")
                .replace("{{dir}}", "\"$_dir\"")
                .replace("{{name}}", "\"$_name\"")
                .replace("{{stem}}", "\"$_stem\"")
                .replace("{{ext}}", "\"$_ext\"")
                .replace("{{parent}}", "\"$_parent\"")
                .trim()
                .to_string();
            script.push_str(&format!("  {}\n", shell_cmd));
        }

        script.push_str("done\n");

        script
    }

    /// Build the Info.plist content for a workflow
    /// Matches the structure of working user-installed Automator Quick Actions.
    /// Only includes NSServices — no CFBundle* keys — matching the pattern used
    /// by working workflows like "Open with UGit.workflow".
    fn build_info_plist(name: &str, target: &Target) -> String {
        // Determine NSSendFileTypes based on target
        let send_types = match target {
            Target::File => "\t\t\t<string>public.item</string>".to_string(),
            Target::Folder => "\t\t\t<string>public.folder</string>".to_string(),
            Target::Both => format!(
                "{}\n{}",
                "\t\t\t<string>public.item</string>",
                "\t\t\t<string>public.folder</string>"
            ),
            Target::Background => "\t\t\t<string>public.folder</string>".to_string(),
        };

        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>NSServices</key>
	<array>
		<dict>
			<key>NSMenuItem</key>
			<dict>
				<key>default</key>
				<string>{name}</string>
			</dict>
			<key>NSMessage</key>
			<string>runWorkflowAsService</string>
			<key>NSRequiredContext</key>
			<dict>
				<key>NSApplicationIdentifier</key>
				<string>com.apple.finder</string>
			</dict>
			<key>NSSendFileTypes</key>
			<array>
{send_types}
			</array>
		</dict>
	</array>
</dict>
</plist>"#
        )
    }

    /// Build the document.wflow content
    /// Matches the exact structure of working Automator Quick Action workflows.
    fn build_document_wflow(item: &MenuItem) -> String {
        let shell_script = Self::build_shell_script(item);
        let input_type = Self::get_input_type(&item.target);
        let uuid = uuid::Uuid::new_v4().to_string().to_uppercase();

        // Escape only &, <, > for XML text content.
        // Do NOT escape " inside <string> elements — Apple's plist parser
        // expects raw quotes in text nodes, matching working system workflows.
        let escaped_script = shell_script
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");

        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>AMApplicationBuild</key>
	<string>521.1</string>
	<key>AMApplicationVersion</key>
	<string>2.10</string>
	<key>AMDocumentVersion</key>
	<string>2</string>
	<key>actions</key>
	<array>
		<dict>
			<key>action</key>
			<dict>
				<key>AMAccepts</key>
				<dict>
					<key>Container</key>
					<string>List</string>
					<key>Optional</key>
					<false/>
					<key>Types</key>
					<array>
						<string>com.apple.cocoa.path</string>
					</array>
				</dict>
				<key>AMActionVersion</key>
				<string>2.0.3</string>
				<key>AMApplication</key>
				<array>
					<string>Automator</string>
				</array>
				<key>AMParameterProperties</key>
				<dict>
					<key>COMMAND_STRING</key>
					<dict/>
					<key>CheckedForUserDefaultShell</key>
					<dict/>
					<key>inputMethod</key>
					<dict/>
					<key>shell</key>
					<dict/>
					<key>source</key>
					<dict/>
				</dict>
				<key>AMProvides</key>
				<dict>
					<key>Container</key>
					<string>List</string>
					<key>Types</key>
					<array>
						<string>com.apple.cocoa.path</string>
					</array>
				</dict>
				<key>ActionBundlePath</key>
				<string>/System/Library/Automator/Run Shell Script.action</string>
				<key>ActionName</key>
				<string>Run Shell Script</string>
				<key>ActionParameters</key>
				<dict>
					<key>COMMAND_STRING</key>
					<string>{escaped_script}</string>
					<key>CheckedForUserDefaultShell</key>
					<true/>
					<key>inputMethod</key>
					<integer>1</integer>
					<key>shell</key>
					<string>/bin/bash</string>
					<key>source</key>
					<string></string>
				</dict>
				<key>BundleIdentifier</key>
				<string>com.apple.RunShellScript</string>
				<key>CFBundleVersion</key>
				<string>2.0.3</string>
				<key>CanShowSelectedItemsWhenRun</key>
				<false/>
				<key>CanShowWhenRun</key>
				<true/>
				<key>Category</key>
				<array>
					<string>AMCategoryUtilities</string>
				</array>
				<key>Class Name</key>
				<string>RunShellScriptAction</string>
				<key>InputUUID</key>
				<string>{uuid}</string>
				<key>Keywords</key>
				<array>
					<string>Shell</string>
					<string>Script</string>
					<string>Command</string>
					<string>Run</string>
					<string>Unix</string>
				</array>
				<key>OutputUUID</key>
				<string>{output_uuid}</string>
				<key>UUID</key>
				<string>{action_uuid}</string>
				<key>UnlocalizedApplications</key>
				<array>
					<string>Automator</string>
				</array>
				<key>arguments</key>
				<dict>
					<key>0</key>
					<dict>
						<key>default value</key>
						<integer>0</integer>
						<key>name</key>
						<string>inputMethod</string>
						<key>required</key>
						<string>0</string>
						<key>type</key>
						<string>0</string>
						<key>uuid</key>
						<string>0</string>
					</dict>
					<key>1</key>
					<dict>
						<key>default value</key>
						<string></string>
						<key>name</key>
						<string>source</string>
						<key>required</key>
						<string>0</string>
						<key>type</key>
						<string>0</string>
						<key>uuid</key>
						<string>1</string>
					</dict>
					<key>2</key>
					<dict>
						<key>default value</key>
						<false/>
						<key>name</key>
						<string>CheckedForUserDefaultShell</string>
						<key>required</key>
						<string>0</string>
						<key>type</key>
						<string>0</string>
						<key>uuid</key>
						<string>2</string>
					</dict>
					<key>3</key>
					<dict>
						<key>default value</key>
						<string></string>
						<key>name</key>
						<string>COMMAND_STRING</string>
						<key>required</key>
						<string>0</string>
						<key>type</key>
						<string>0</string>
						<key>uuid</key>
						<string>3</string>
					</dict>
					<key>4</key>
					<dict>
						<key>default value</key>
						<string>/bin/sh</string>
						<key>name</key>
						<string>shell</string>
						<key>required</key>
						<string>0</string>
						<key>type</key>
						<string>0</string>
						<key>uuid</key>
						<string>4</string>
					</dict>
				</dict>
				<key>isViewVisible</key>
				<true/>
				<key>location</key>
				<string>309.500000:631.000000</string>
				<key>nibPath</key>
				<string>/System/Library/Automator/Run Shell Script.action/Contents/Resources/Base.lproj/main.nib</string>
			</dict>
			<key>isViewVisible</key>
			<true/>
		</dict>
	</array>
	<key>connectors</key>
	<dict/>
	<key>workflowMetaData</key>
	<dict>
		<key>serviceApplicationBundleID</key>
		<string>com.apple.finder</string>
		<key>serviceApplicationPath</key>
		<string>/System/Library/CoreServices/Finder.app</string>
		<key>serviceInputTypeIdentifier</key>
		<string>{input_type}</string>
		<key>serviceOutputTypeIdentifier</key>
		<string>com.apple.Automator.nothing</string>
		<key>serviceProcessesInput</key>
		<integer>0</integer>
		<key>workflowTypeIdentifier</key>
		<string>com.apple.Automator.servicesMenu</string>
	</dict>
</dict>
</plist>"#,
            escaped_script = escaped_script,
            uuid = uuid,
            output_uuid = uuid::Uuid::new_v4().to_string().to_uppercase(),
            action_uuid = uuid::Uuid::new_v4().to_string().to_uppercase(),
            input_type = input_type,
        )
    }

    /// Get the Automator input type identifier based on target.
    /// Automator uses `com.apple.Automator.fileSystemObject` for all file/folder
    /// inputs. The file-vs-folder distinction is handled by `NSSendFileTypes`
    /// in Info.plist, not by the input type identifier.
    fn get_input_type(_target: &Target) -> &'static str {
        "com.apple.Automator.fileSystemObject"
    }

    /// Create a single .workflow bundle
    fn create_workflow(&self, item: &MenuItem, _group: &str, dry_run: bool) -> Result<()> {
        let workflow_path = self.workflow_path(&item.name);
        let contents_dir = workflow_path.join("Contents");
        let quicklook_dir = contents_dir.join("QuickLook");

        if dry_run {
            println!(
                "  {} Would create: {}",
                "[dry-run]".yellow(),
                workflow_path.display()
            );
            return Ok(());
        }

        // Create directory structure (Contents/ and Contents/QuickLook/)
        fs::create_dir_all(&contents_dir)
            .with_context(|| format!("Failed to create directory: {}", contents_dir.display()))?;
        fs::create_dir_all(&quicklook_dir)
            .with_context(|| format!("Failed to create QuickLook directory: {}", quicklook_dir.display()))?;

        // Write Info.plist
        let info_plist = Self::build_info_plist(&item.name, &item.target);
        fs::write(contents_dir.join("Info.plist"), info_plist)
            .context("Failed to write Info.plist")?;

        // Write document.wflow
        let document_wflow = Self::build_document_wflow(item);
        fs::write(contents_dir.join("document.wflow"), document_wflow)
            .context("Failed to write document.wflow")?;

        println!(
            "  {} {}",
            "installed".green(),
            item.name
        );

        Ok(())
    }

    /// Recursively install menu items (flatten children with prefix for macOS)
    fn install_recursive(
        &self,
        items: &[MenuItem],
        group: &str,
        prefix: &str,
        dry_run: bool,
    ) -> Result<()> {
        for item in items {
            if item.separator {
                continue;
            }

            if !item.children.is_empty() {
                // macOS Quick Actions don't support nesting,
                // so flatten with a prefix like "[Git Actions] Git Status"
                let child_prefix = if prefix.is_empty() {
                    format!("[{}] ", item.name)
                } else {
                    format!("{}[{}] ", prefix, item.name)
                };
                self.install_recursive(&item.children, group, &child_prefix, dry_run)?;
            } else {
                // Create a modified item with the prefixed name
                let mut prefixed_item = item.clone();
                if !prefix.is_empty() {
                    prefixed_item.name = format!("{}{}", prefix, item.name);
                }
                self.create_workflow(&prefixed_item, group, dry_run)?;
            }
        }
        Ok(())
    }
}

impl Platform for MacOSPlatform {
    fn install_item(&self, item: &MenuItem, group: &str, dry_run: bool) -> Result<()> {
        self.create_workflow(item, group, dry_run)
    }

    fn install_all(
        &self,
        items: &[MenuItem],
        group: &str,
        _submenu: bool,
        dry_run: bool,
    ) -> Result<()> {
        // Ensure services directory exists
        if !dry_run {
            fs::create_dir_all(&self.services_dir).with_context(|| {
                format!(
                    "Failed to create Services directory: {}",
                    self.services_dir.display()
                )
            })?;
        }

        self.install_recursive(items, group, "", dry_run)
    }

    fn remove_all(&self, _group: &str) -> Result<()> {
        let prefix = format!("{}", RMENU_PREFIX);
        let mut removed = 0;

        if self.services_dir.exists() {
            for entry in fs::read_dir(&self.services_dir)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(&prefix) && name.ends_with(".workflow") {
                    fs::remove_dir_all(entry.path())?;
                    let display_name = name
                        .trim_start_matches(&prefix)
                        .trim_end_matches(".workflow")
                        .replace('_', " ");
                    println!("  {} {}", "removed".red(), display_name);
                    removed += 1;
                }
            }
        }

        if removed == 0 {
            println!("  No rmenu items found to remove.");
        } else {
            println!("\n  Removed {} item(s) total.", removed);
        }

        Ok(())
    }

    fn remove_item(&self, name: &str, _group: &str) -> Result<()> {
        let workflow_path = self.workflow_path(name);
        if workflow_path.exists() {
            fs::remove_dir_all(&workflow_path)?;
            println!("  {} {}", "removed".red(), name);
        } else {
            println!("  Menu item '{}' not found.", name);
        }
        Ok(())
    }

    fn list_items(&self, _group: &str) -> Result<Vec<String>> {
        let prefix = format!("{}", RMENU_PREFIX);
        let mut items = Vec::new();

        if self.services_dir.exists() {
            for entry in fs::read_dir(&self.services_dir)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(&prefix) && name.ends_with(".workflow") {
                    let display_name = name
                        .trim_start_matches(&prefix)
                        .trim_end_matches(".workflow")
                        .replace('_', " ");
                    items.push(display_name);
                }
            }
        }

        Ok(items)
    }

    fn name(&self) -> &'static str {
        "macOS"
    }
}
