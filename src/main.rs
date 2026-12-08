mod api;
mod attachment;
mod auth;
mod case;
mod cli;
mod context;
mod credentials;
mod ids;
mod markup;
mod milestone;
mod output;
mod plan;
mod project;
mod prompt;
mod raw;
mod result;
mod run;
mod section;
mod skill;
mod status;
mod suite;
mod test;
#[cfg(test)]
mod testing;
mod upgrade;

use anyhow::Result;
use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};
use std::ffi::OsString;

use cli::{Cli, Command};
use context::Ctx;

/// What a command line asks for.
enum Asked {
    Command(Box<Cli>),
    /// The words after `--skill`, and whether `--json` came with them.
    Skill(Vec<String>, bool),
}

/// Parse a command line, on which `--skill` stands in for the command.
fn parse(argv: impl IntoIterator<Item = OsString>) -> Result<Asked, clap::Error> {
    let argv: Vec<OsString> = argv.into_iter().collect();
    match Cli::try_parse_from(&argv) {
        Ok(cli) if cli.skill.is_none() => Ok(Asked::Command(Box::new(cli))),
        Ok(_) => Err(Cli::command().error(
            ErrorKind::ArgumentConflict,
            "--skill cannot be used with a command",
        )),
        // Clap requires a command, so --skill is read from a parse that requires none.
        Err(e) if e.kind() == ErrorKind::MissingSubcommand => {
            let lenient = Cli::command().subcommand_required(false);
            match lenient.try_get_matches_from(&argv) {
                Ok(found) if found.contains_id("skill") => {
                    let request = found.get_many::<String>("skill");
                    Ok(Asked::Skill(
                        request.unwrap_or_default().cloned().collect(),
                        found.get_flag("json"),
                    ))
                }
                _ => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}

fn main() -> Result<()> {
    // Exit quietly when stdout closes early, as when piped into head, instead of panicking.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let cli = match parse(std::env::args_os()) {
        Ok(Asked::Command(cli)) => *cli,
        Ok(Asked::Skill(request, json)) => return skill::run(&request, json),
        Err(e) => e.exit(),
    };
    api::init_tls();

    match cli.command {
        // Auth reads and stores logins itself, so it runs without one.
        Command::Auth(cmd) => auth::run(cli.site.as_deref(), cli.json, cli.yes, cmd),
        // Upgrade reaches only GitHub.
        Command::Upgrade(args) => upgrade::run(&args, cli.json),
        command => dispatch(&Ctx::new(cli.site.as_deref(), cli.json, cli.yes)?, command),
    }
}

/// Run a command that reaches TestRail with the login in `ctx`.
fn dispatch(ctx: &Ctx, command: Command) -> Result<()> {
    match command {
        Command::Auth(_) | Command::Upgrade(_) => unreachable!("runs before a login is read"),
        Command::Project(cmd) => project::run(ctx, cmd),
        Command::Suite(cmd) => suite::run(ctx, cmd),
        Command::Section(cmd) => section::run(ctx, cmd),
        Command::Case(cmd) => case::run(ctx, cmd),
        Command::Milestone(cmd) => milestone::run(ctx, cmd),
        Command::Plan(cmd) => plan::run(ctx, cmd),
        Command::Run(cmd) => run::run(ctx, cmd),
        Command::Test(cmd) => test::run(ctx, cmd),
        Command::Result(cmd) => result::run(ctx, cmd),
        Command::Attachment(cmd) => attachment::run(ctx, cmd),
        Command::Status(cmd) => status::run(ctx, cmd),
        Command::Api(args) => raw::run(ctx, args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Split a command line into words, honoring single and double quotes.
    fn words(line: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut word = String::new();
        let mut quote = None;
        let mut open = false;
        for c in line.chars() {
            match (quote, c) {
                (Some(q), c) if c == q => quote = None,
                (None, '\'' | '"') => (quote, open) = (Some(c), true),
                (None, c) if c.is_whitespace() => {
                    if open {
                        out.push(std::mem::take(&mut word));
                    }
                    open = false;
                }
                (_, c) => {
                    word.push(c);
                    open = true;
                }
            }
        }
        if open {
            out.push(word);
        }
        out
    }

    fn argv(line: &str) -> Vec<OsString> {
        words(line).into_iter().map(OsString::from).collect()
    }

    /// Each `testrail-arriba` invocation a skill shows, from its code blocks and its tables.
    fn invocations(text: &str) -> Vec<String> {
        let mut found = Vec::new();
        // A backslash continues a command on the next line.
        for line in text.replace("\\\n", "").lines() {
            let spans: Vec<&str> = if line.starts_with("testrail-arriba ") {
                // A trailing comment or a heredoc is not part of the command.
                let end = line.find("  #").or(line.find(" <<")).unwrap_or(line.len());
                vec![line[..end].trim_end()]
            } else if line.starts_with('|') {
                line.split('`').skip(1).step_by(2).collect()
            } else {
                Vec::new()
            };
            for span in spans {
                if let Some(at) = span.find("testrail-arriba ") {
                    found.push(span[at..].to_string());
                }
            }
        }
        found
    }

    #[test]
    fn the_skills_show_only_commands_that_parse() {
        let mut total = 0;
        for skill in skill::SKILLS {
            let shown = invocations(skill.text);
            assert!(!shown.is_empty(), "{} shows no command", skill.id);
            total += shown.len();
            for line in shown {
                match parse(argv(&line)) {
                    Ok(Asked::Command(_)) => {}
                    // A request must also name a skill that exists.
                    Ok(Asked::Skill(request, json)) => {
                        if let Err(e) = skill::render(&request, json) {
                            panic!("{line}\n{e}");
                        }
                    }
                    Err(e) => panic!("{line}\n{e}"),
                }
            }
        }
        // Every code block contributes.
        assert!(total > 20, "found only {total}");
    }

    #[test]
    fn a_continued_command_is_one_invocation() {
        let text = "testrail-arriba result add --test T1001 -s failed \\\n  --steps steps.json\n\
                    op read op://Private/TestRail/credential\n";
        assert_eq!(
            invocations(text),
            ["testrail-arriba result add --test T1001 -s failed   --steps steps.json"]
        );
    }

    #[test]
    fn a_comment_or_a_heredoc_ends_an_invocation() {
        let text = "testrail-arriba plan view 15      # entries with every run\n\
                    testrail-arriba api add_run/2 -d - <<'JSON'\n{}\nJSON\n";
        assert_eq!(
            invocations(text),
            [
                "testrail-arriba plan view 15",
                "testrail-arriba api add_run/2 -d -"
            ]
        );
    }

    #[test]
    fn skill_stands_in_for_the_command() {
        let asked = |line: &str| parse(argv(line));
        let request = |line: &str| match asked(line) {
            Ok(Asked::Skill(request, json)) => (request.join(" "), json),
            Ok(Asked::Command(_)) => panic!("{line} parsed as a command"),
            Err(e) => panic!("{line}\n{e}"),
        };
        assert_eq!(request("testrail-arriba --skill"), (String::new(), false));
        assert_eq!(
            request("testrail-arriba --skill list"),
            ("list".into(), false)
        );
        assert_eq!(
            request("testrail-arriba --skill list --json"),
            ("list".into(), true)
        );
        assert_eq!(
            request("testrail-arriba --json --skill list"),
            ("list".into(), true)
        );
        assert_eq!(
            request("testrail-arriba --skill export testrail-arriba"),
            ("export testrail-arriba".into(), false)
        );

        let kind = |line: &str| asked(line).err().map(|e| e.kind());
        // Without --skill a command is still required.
        assert_eq!(
            kind("testrail-arriba --json"),
            Some(ErrorKind::MissingSubcommand)
        );
        assert_eq!(
            kind("testrail-arriba --skill show testrail-arriba test view T1001"),
            Some(ErrorKind::ArgumentConflict)
        );
        assert!(matches!(
            asked("testrail-arriba test view T1001"),
            Ok(Asked::Command(_))
        ));
    }

    #[test]
    fn words_keep_quoted_text_together() {
        assert_eq!(
            words(r#"result add -t T1001 --comment 'Fails at "Submit"' --version "2.1 beta" ''"#),
            [
                "result",
                "add",
                "-t",
                "T1001",
                "--comment",
                r#"Fails at "Submit""#,
                "--version",
                "2.1 beta",
                ""
            ]
        );
    }
}
