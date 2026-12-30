use zed_extension_api::lsp::{CompletionKind, Symbol, SymbolKind};
use zed_extension_api::{CodeLabel, CodeLabelSpan};

const MENU_COLUMNS: usize = 56;

pub fn completion(label: &str, kind: CompletionKind, detail: &str, namespace: &str) -> Option<CodeLabel> {
    let highlight = match kind {
        CompletionKind::Method => "function.method",
        CompletionKind::Function => "function",
        CompletionKind::Field => "property",
        CompletionKind::Constant | CompletionKind::EnumMember => "constant",
        CompletionKind::Class | CompletionKind::Interface | CompletionKind::Enum => "type",
        CompletionKind::Variable if label.ends_with(':') => "variable.parameter",
        CompletionKind::Variable if label == "$this" => "variable.builtin",
        CompletionKind::Variable => "variable",
        CompletionKind::Keyword => "keyword",
        _ => return None,
    };

    let mut spans = vec![CodeLabelSpan::literal(label, Some(highlight.to_owned()))];
    if highlight == "property" && !detail.is_empty() {
        spans.push(plain(": "));
        spans.extend(colour(detail));
    } else if let Some(signature) = detail.strip_prefix(label) {
        spans.extend(colour(&fit(signature, MENU_COLUMNS.saturating_sub(label.chars().count()))));
    } else if let Some(namespace) = detail.strip_suffix(label).and_then(|detail| detail.strip_suffix('\\')) {
        spans.push(plain(&format!(" {namespace}")));
    } else if !detail.is_empty() {
        spans.push(plain(" "));
        spans.extend(colour(detail));
    } else if !matches!(namespace, "" | "\\") {
        spans.push(plain(&format!(" {namespace}")));
    }

    Some(CodeLabel { code: String::new(), spans, filter_range: (0..label.len()).into() })
}

pub fn symbol(symbol: &Symbol) -> Option<CodeLabel> {
    let (highlight, call) = match symbol.kind {
        SymbolKind::Class | SymbolKind::Interface | SymbolKind::Enum => ("type", ""),
        SymbolKind::Function => ("function", "()"),
        SymbolKind::Method | SymbolKind::Constructor => ("function.method", "()"),
        SymbolKind::Property => ("property", ""),
        SymbolKind::Constant | SymbolKind::EnumMember => ("constant", ""),
        _ => return None,
    };

    let name = symbol.name.as_str();
    let (owner, member) = name.rsplit_once("::").map_or((None, name), |(owner, member)| (Some(owner), member));
    let qualified = owner.unwrap_or(name);
    let (namespace, short) = qualified.split_at(qualified.rfind('\\').map_or(0, |index| index + 1));

    let mut spans = Vec::new();
    if !namespace.is_empty() {
        spans.push(CodeLabelSpan::literal(namespace, Some("comment".to_owned())));
    }
    if owner.is_some() {
        spans.extend([CodeLabelSpan::literal(short, Some("type".to_owned())), plain("::")]);
        spans.push(CodeLabelSpan::literal(member, Some(highlight.to_owned())));
    } else {
        spans.push(CodeLabelSpan::literal(short, Some(highlight.to_owned())));
    }
    if !call.is_empty() {
        spans.push(plain(call));
    }

    Some(CodeLabel { code: String::new(), spans, filter_range: (0..name.len()).into() })
}

fn plain(text: &str) -> CodeLabelSpan {
    CodeLabelSpan::literal(text, None)
}

fn fit(signature: &str, columns: usize) -> String {
    if signature.chars().count() <= columns {
        return signature.to_owned();
    }

    let Some((parameters, rest)) = signature.strip_prefix('(').and_then(split_parameters) else {
        return signature.to_owned();
    };

    let names: Vec<_> = parameters
        .into_iter()
        .map(|parameter| {
            let name = parameter.find('$').unwrap_or(0);
            &parameter[parameter[..name].trim_end_matches(['&', '.']).len()..]
        })
        .collect();

    format!("({}){}", names.join(", "), if rest.starts_with(": (") { "" } else { rest })
}

fn split_parameters(list: &str) -> Option<(Vec<&str>, &str)> {
    let (mut parameters, mut start, mut depth, mut quote, mut previous) = (Vec::new(), 0, 0_u32, None, ' ');
    for (index, character) in list.char_indices() {
        match character {
            _ if quote.is_some() => {
                if quote == Some(character) && previous != '\\' {
                    quote = None;
                }
            }
            '\'' | '"' => quote = Some(character),
            '(' | '[' | '{' | '<' => depth += 1,
            ')' if depth == 0 => {
                parameters.push(list[start..index].trim());
                return Some((parameters, &list[index + 1..]));
            }
            '>' if previous == '=' => {}
            ')' | ']' | '}' | '>' => depth = depth.checked_sub(1)?,
            ',' if depth == 0 => {
                parameters.push(list[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
        previous = character;
    }

    None
}

fn colour(text: &str) -> Vec<CodeLabelSpan> {
    let (mut spans, mut rest, mut is_value) = (Vec::new(), text, false);
    while let Some(first) = rest.chars().next() {
        let is_word = |character: char| character.is_alphanumeric() || matches!(character, '_' | '\\' | '-');
        let length = match first {
            '$' => 1 + rest[1..].find(|c: char| !is_word(c) || c == '-').unwrap_or(rest.len() - 1),
            '\'' | '"' => rest[1..].find(first).map_or(rest.len(), |end| end + 2),
            '0'..='9' => rest.find(|c: char| !c.is_alphanumeric() && c != '.').unwrap_or(rest.len()),
            _ if is_word(first) => rest.find(|c| !is_word(c)).unwrap_or(rest.len()),
            _ => rest.find(|c| is_word(c) || matches!(c, '$' | '\'' | '"')).unwrap_or(rest.len()),
        };
        let (token, tail) = rest.split_at(length);
        let highlight = match first {
            '$' => Some("variable"),
            '\'' | '"' => Some("string"),
            '0'..='9' => Some("number"),
            _ if is_word(first) => Some(match token {
                "null" | "true" | "false" => "constant.builtin",
                "is" | "not" | "of" | "as" => "keyword",
                _ if is_value => "constant",
                _ if token.contains(|c: char| c.is_uppercase() || c == '\\') => "type",
                _ => "type.builtin",
            }),
            _ => {
                is_value = token.trim_end().ends_with('=') || (is_value && !token.contains([',', ')']));
                None
            }
        };
        spans.push(CodeLabelSpan::literal(token, highlight.map(str::to_owned)));
        rest = tail;
    }

    spans
}

#[cfg(test)]
mod tests;
