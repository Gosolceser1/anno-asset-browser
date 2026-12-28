//! Asked by Claude Code each time a chat wants to end its turn (the `Stop` hook in
//! `.claude/settings.json`). While the chat's own list in the work lists has an open piece, it is
//! sent back to it. It never stands in the way when the chat asks the user something, when its
//! list says `paused`, or when anything here cannot be read.

use std::io::Read;

fn main() {
    let mut asked = String::new();
    let lists = std::env::args().nth(1).and_then(|own| {
        let folder = std::env::var("CLAUDE_PROJECT_DIR").unwrap_or_default();
        std::fs::read_to_string(std::path::Path::new(&folder).join(own)).ok()
    });
    if std::io::stdin().read_to_string(&mut asked).is_err() {
        return;
    }
    if let Some(piece) = lists.and_then(|lists| next_piece(&asked, &lists)) {
        let text = format!(
            "Your list in docs/shared/plans/work-lists.md still has an open piece: {piece} \
             Go on with it, or with the next one that needs no queue. Mark what is done with its \
             proof, [w] what waits for a job, [?] what only the user can decide. If the user told \
             you to stop, write `paused` under your heading and end the turn."
        );
        println!("{{\"decision\":\"block\",\"reason\":\"{}\"}}", escaped(&text));
    }
}

/// The piece this chat should go on with; none when it may end its turn.
fn next_piece(asked: &str, lists: &str) -> Option<String> {
    let chat = text_of(asked, "session_id").filter(|own| !own.is_empty())?;
    let said = text_of(asked, "last_assistant_message").unwrap_or_default();
    if said.trim_end_matches([' ', '\n', '*', '_']).ends_with('?') {
        return None;
    }
    let part = lists.split("\n## ").skip(1).find(|part| part.contains(&chat))?;
    if part.lines().any(|line| line.trim() == "paused") {
        return None;
    }
    let find = |mark: &str| part.lines().find_map(|line| line.strip_prefix(mark));
    // A piece one is on may be waiting for a job of its own; one not begun is waiting for nothing.
    let on = if has_jobs(asked) { None } else { find("- [>] ") };
    on.or_else(|| find("- [ ] ")).map(|own| own.trim().to_string())
}

/// What follows `"key":` in the question.
fn after<'a>(asked: &'a str, key: &str) -> Option<&'a str> {
    let key = format!("\"{key}\"");
    let rest = asked[asked.find(&key)? + key.len()..].trim_start();
    Some(rest.strip_prefix(':')?.trim_start())
}

fn has_jobs(asked: &str) -> bool {
    after(asked, "background_tasks")
        .and_then(|rest| rest.strip_prefix('['))
        .is_some_and(|rest| !rest.trim_start().starts_with(']'))
}

fn text_of(asked: &str, key: &str) -> Option<String> {
    let mut letters = after(asked, key)?.strip_prefix('"')?.chars();
    let mut text = String::new();
    loop {
        match letters.next()? {
            '"' => return Some(text),
            '\\' => match letters.next()? {
                'n' | 'r' | 't' => text.push('\n'),
                other => text.push(other),
            },
            letter => text.push(letter),
        }
    }
}

fn escaped(text: &str) -> String {
    text.chars()
        .flat_map(|letter| match letter {
            '"' | '\\' => vec!['\\', letter],
            letter if letter < ' ' => vec![' '],
            letter => vec![letter],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTS: &str = "# Lists\n\n## A\n\nChat: aa-1\n\n- [x] old\n- [>] now\n- [ ] later\n\n\
                         ## B\n\nChat: bb-2\n\n- [w] waits\n- [?] user\n\n\
                         ## C\n\nChat: cc-3\npaused\n\n- [ ] open\n";

    fn asked(chat: &str, said: &str, jobs: &str) -> String {
        format!(
            "{{\"session_id\":\"{chat}\",\"last_assistant_message\":\"{said}\",\
             \"background_tasks\": [{jobs}]}}"
        )
    }

    #[test]
    fn an_open_piece_sends_the_chat_back() {
        assert_eq!(next_piece(&asked("aa-1", "Done.", ""), LISTS).as_deref(), Some("now"));
        let own = asked("aa-1", "Say \\\"hi\\\".", "{\"id\":\"1\"}");
        assert_eq!(next_piece(&own, LISTS).as_deref(), Some("later"));
    }

    #[test]
    fn it_may_stop_for_the_user_and_with_nothing_open() {
        assert_eq!(next_piece(&asked("aa-1", "Done.\\n\\n**Install it?**", ""), LISTS), None);
        assert_eq!(next_piece(&asked("bb-2", "Done.", ""), LISTS), None);
        assert_eq!(next_piece(&asked("cc-3", "Done.", ""), LISTS), None);
        assert_eq!(next_piece(&asked("dd-4", "Done.", ""), LISTS), None);
        assert_eq!(next_piece("", LISTS), None);
    }
}
