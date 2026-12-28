//! The colours of a shader, a Lua or a Python text: comments, texts in quotes, directives and the
//! words of the language itself (`code_spans` of app/text_page.py). Few, so that each keeps its
//! meaning, and those that XML has.
use super::colored::{Paint, Span};

struct Language {
    /// How a comment begins that ends with the line, and one that has an end of its own.
    line: &'static str,
    block: Option<(&'static str, &'static str)>,
    has_directives: bool,
    words: &'static str,
}

const SHADER: Language = Language {
    line: "//",
    block: Some(("/*", "*/")),
    has_directives: true,
    words: "break case cbuffer const continue default discard do else enum for if in inout out \
            return shared static struct switch typedef uniform while",
};
const LUA: Language = Language {
    line: "--",
    block: Some(("--[[", "]]")),
    has_directives: false,
    words: "and break do else elseif end false for function goto if in local nil not or repeat \
            return then true until while",
};
const PYTHON: Language = Language {
    line: "#",
    block: None,
    has_directives: false,
    words: "and as assert break class continue def del elif else except False finally for from \
            global if import in is lambda None nonlocal not or pass raise return True try while \
            with yield",
};

fn language(ending: &str) -> Option<&'static Language> {
    match ending {
        "fx" | "fxh" | "hlsl" | "usf" | "glsl" => Some(&SHADER),
        "lua" => Some(&LUA),
        "py" => Some(&PYTHON),
        _ => None,
    }
}

fn is_word(own: u8) -> bool {
    own.is_ascii_alphanumeric() || own == b'_' || own >= 0x80
}

/// Where the text in quotes ends that begins at *from*, with them; None: not in this line.
fn quoted(text: &[u8], from: usize) -> Option<usize> {
    let mut at = from + 1;
    loop {
        match text.get(at)? {
            b'\r' | b'\n' => return None,
            b'\\' if !matches!(text.get(at + 1)?, b'\r' | b'\n') => at += 2,
            b'\\' => return None,
            own if *own == text[from] => return Some(at + 1),
            _ => at += 1,
        }
    }
}

/// The colours of a *text* whose file has that *ending*; None: of another kind.
pub fn spans(ending: &str, text: &str) -> Option<Vec<Span>> {
    let own = language(ending)?;
    let (bytes, mut found) = (text.as_bytes(), Vec::new());
    let (mut at, mut begins_line) = (0, true);
    while at < bytes.len() {
        let rest = &bytes[at..];
        let line = || {
            rest.iter().position(|own| b"\r\n".contains(own)).map_or(bytes.len(), |own| at + own)
        };
        let block = own.block.filter(|own| rest.starts_with(own.0.as_bytes()));
        let is_directive = own.has_directives && begins_line && rest[0] == b'#';
        let (end, paint) = if let Some((begin, end)) = block {
            let from = at + begin.len();
            let until = text[from..].find(end).map_or(bytes.len(), |own| from + own + end.len());
            (until, Some(Paint::Comment))
        } else if rest.starts_with(own.line.as_bytes()) {
            (line(), Some(Paint::Comment))
        } else if is_directive {
            let is_free = |own: &&u8| matches!(own, b' ' | b'\t');
            let name = at + 1 + rest[1..].iter().take_while(is_free).count();
            let end = name + bytes[name..].iter().take_while(|own| is_word(**own)).count();
            (end, (end > name).then_some(Paint::Declaration))
        } else if matches!(rest[0], b'"' | b'\'') {
            let end = quoted(bytes, at);
            (end.unwrap_or(at + 1), end.map(|_| Paint::Quoted))
        } else if is_word(rest[0]) {
            let end = at + rest.iter().take_while(|own| is_word(**own)).count();
            let is_own = own.words.split(' ').any(|own| own.as_bytes() == &bytes[at..end]);
            (end, is_own.then_some(Paint::Value))
        } else {
            (at + 1, None)
        };
        begins_line = match rest[0] {
            b'\n' => true,
            b' ' | b'\t' => begins_line,
            _ => false,
        };
        if let Some(paint) = paint {
            found.push((at..end, paint));
        }
        at = end;
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted<'a>(ending: &str, text: &'a str) -> Vec<(&'a str, Paint)> {
        let own = spans(ending, text).unwrap();
        own.into_iter().map(|(place, paint)| (&text[place], paint)).collect()
    }

    #[test]
    fn a_shader_has_directives_and_comments() {
        let text = "  # include \"a.fxh\" // for if\nfloat iff = 1; /* if\n */ return x;";
        let own = [
            ("# include", Paint::Declaration),
            ("\"a.fxh\"", Paint::Quoted),
            ("// for if", Paint::Comment),
            ("/* if\n */", Paint::Comment),
            ("return", Paint::Value),
        ];
        let own = own.map(|(text, paint)| (text.trim_start(), paint));
        assert_eq!(painted("fx", text), own);
    }

    #[test]
    fn lua_has_two_kinds_of_comments() {
        let own = painted("lua", "--[[ a\nb ]] local x = 'it\\'s' -- end\nend");
        let words: Vec<_> = own.iter().map(|own| own.0).collect();
        assert_eq!(words, ["--[[ a\nb ]]", "local", "'it\\'s'", "-- end", "end"]);
    }

    #[test]
    fn an_open_quote_is_none() {
        assert_eq!(
            painted("py", "# é \"x\nx = \"open\nif"),
            [("# é \"x", Paint::Comment), ("if", Paint::Value)]
        );
        assert!(spans("txt", "if").is_none());
    }
}
