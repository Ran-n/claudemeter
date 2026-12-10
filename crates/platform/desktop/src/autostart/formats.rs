/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:55:19.481201
+ Revised: 	2026/12/10 08:00:08.490389
*/

//! The text of a logon entry in each non-Windows format: a freedesktop `.desktop` file and a
//! macOS LaunchAgent property list. Pure functions, so they are tested on every platform.

/// A freedesktop autostart entry; each word quoted as its `Exec` key asks.
pub(super) fn desktop_entry(name: &str, words: &[&str]) -> String {
    let quoted: Vec<String> = words
        .iter()
        .map(|word| {
            let escaped: String = word
                .chars()
                .flat_map(|c| match c {
                    // Escaped once for the quoted word and once more for the key's own value.
                    '\\' => "\\\\\\\\".chars().collect::<Vec<_>>(),
                    '"' | '`' | '$' => vec!['\\', '\\', c],
                    '%' => vec!['%', '%'],
                    other => vec![other],
                })
                .collect();
            format!("\"{escaped}\"")
        })
        .collect();
    format!("[Desktop Entry]\nType=Application\nName={name}\nExec={}\nTerminal=false\n", quoted.join(" "))
}

pub(super) fn launch_agent(name: &str, words: &[&str]) -> String {
    let words: String = words
        .iter()
        .map(|word| word.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
        .map(|word| format!("\t\t<string>{word}</string>\n"))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\t<key>Label</key>\n\t<string>com.breren.{name}</string>\n\
         \t<key>ProgramArguments</key>\n\t<array>\n{words}\t</array>\n\t<key>RunAtLoad</key>\n\t<true/>\n</dict>\n</plist>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entries_quote_awkward_paths() {
        let text = desktop_entry("app", &["/opt/My $App/100%", "--minimized"]);
        assert!(text.contains("Exec=\"/opt/My \\\\$App/100%%\" \"--minimized\"\n"), "{text}");
    }

    #[test]
    fn launch_agents_escape_markup() {
        let text = launch_agent("app", &["/Apps/A&B", "--minimized"]);
        assert!(text.contains("<string>/Apps/A&amp;B</string>") && text.contains("com.breren.app"), "{text}");
    }
}
