//! Script guidance (PowerShell `param(...)`, Batch positional arguments, Registry change summaries) and bounded
//! read-only source previews for the Details inspector.

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;

use crate::describe::join_comment_lines;
use crate::providers::ProviderId;
use crate::registry::parse::{Operation, parse as parse_registry};
use crate::text::decode;

/// Maximum lines included in a source preview.
pub const MAX_PREVIEW_LINES: usize = 200;
/// Maximum bytes read for a source preview (even so UTF-16 BOM pairs stay aligned).
pub const MAX_PREVIEW_BYTES: usize = 64 * 1024;
/// Maximum bytes decoded when extracting structured script guidance.
const MAX_GUIDANCE_BYTES: usize = 256 * 1024;
/// Maximum registry operations surfaced in the Details inspector summary.
pub const MAX_REGISTRY_CHANGES: usize = 25;
/// Maximum characters displayed for a single registry value preview.
const MAX_REGISTRY_VALUE_CHARS: usize = 120;

/// A bounded, read-only snippet of an entry's source file or custom command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SourcePreview {
    pub text: String,
    pub line_count: u32,
    pub truncated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PowerShellParameterKind {
    Switch,
    Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PowerShellParameter {
    pub name: String,
    pub kind: PowerShellParameterKind,
    pub type_name: Option<String>,
    pub default_value: Option<String>,
    pub description: Option<String>,
    pub mandatory: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BatchParameterHint {
    /// Positional token such as `%1` or `%*`.
    pub token: String,
    /// Optional variable name inferred from `set "target=%~1"`.
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RegistryChangeAction {
    CreateKey,
    DeleteKey,
    SetValue,
    DeleteValue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RegistryChangeSummary {
    pub action: RegistryChangeAction,
    pub key: String,
    /// Empty string for the key's `(Default)` value (`@=`), `None` for key operations.
    pub value_name: Option<String>,
    /// Readable preview of the value data for `SetValue` operations.
    pub value_data: Option<String>,
}

/// Structured guidance extracted from an entry's file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum EntryGuidance {
    #[default]
    None,
    PowerShell {
        parameters: Vec<PowerShellParameter>,
    },
    Batch {
        hints: Vec<BatchParameterHint>,
    },
    Registry {
        changes: Vec<RegistryChangeSummary>,
        total_changes: u32,
    },
}

/// Builds a bounded preview from already-decoded text (such as a custom command).
pub fn source_preview_from_text(text: &str) -> SourcePreview {
    let byte_truncated = text.len() > MAX_PREVIEW_BYTES;
    let slice = truncate_utf8_boundary(text, MAX_PREVIEW_BYTES);
    build_preview(slice, byte_truncated)
}

/// Reads an entry's file once (bounded) to extract both its guidance and read-only source preview.
/// Missing or unreadable files yield `(EntryGuidance::None, None)` instead of failing details.
pub fn inspect_file(path: &Path, provider: ProviderId) -> (EntryGuidance, Option<SourcePreview>) {
    let needs_guidance = matches!(
        provider,
        ProviderId::PowerShell | ProviderId::Batch | ProviderId::Registry
    );
    let read_limit = if needs_guidance {
        MAX_GUIDANCE_BYTES
    } else {
        MAX_PREVIEW_BYTES
    };
    let Ok(file) = File::open(path) else {
        return (EntryGuidance::None, None);
    };
    let mut raw = Vec::new();
    if file
        .take((read_limit + 1) as u64)
        .read_to_end(&mut raw)
        .is_err()
    {
        return (EntryGuidance::None, None);
    }

    let preview_byte_truncated = raw.len() > MAX_PREVIEW_BYTES;
    let preview_bytes = &raw[..raw.len().min(MAX_PREVIEW_BYTES)];
    let preview_decoded = decode(preview_bytes);
    let preview = build_preview(&preview_decoded, preview_byte_truncated);

    let guidance = if needs_guidance {
        let guidance_bytes = &raw[..raw.len().min(MAX_GUIDANCE_BYTES)];
        let decoded = if guidance_bytes.len() == preview_bytes.len() {
            preview_decoded
        } else {
            decode(guidance_bytes)
        };
        extract_guidance(provider, &decoded)
    } else {
        EntryGuidance::None
    };

    (guidance, Some(preview))
}

/// Extracts structured guidance from decoded script text for supported providers.
pub fn extract_guidance(provider: ProviderId, text: &str) -> EntryGuidance {
    match provider {
        ProviderId::PowerShell => extract_powershell_guidance(text),
        ProviderId::Batch => extract_batch_guidance(text),
        ProviderId::Registry => extract_registry_guidance(text),
        _ => EntryGuidance::None,
    }
}

fn build_preview(decoded: &str, byte_truncated: bool) -> SourcePreview {
    if decoded.is_empty() {
        return SourcePreview {
            text: String::new(),
            line_count: 0,
            truncated: byte_truncated,
        };
    }
    let normalized = decoded.replace("\r\n", "\n").replace('\r', "\n");
    // Drop a single trailing newline so line_count reflects actual source lines rather than an empty ghost line.
    let trimmed = normalized.strip_suffix('\n').unwrap_or(&normalized);
    let mut lines = trimmed.split('\n');
    let mut kept = Vec::with_capacity(MAX_PREVIEW_LINES);
    for line in lines.by_ref().take(MAX_PREVIEW_LINES) {
        kept.push(line);
    }
    let line_truncated = lines.next().is_some();
    SourcePreview {
        line_count: u32::try_from(kept.len()).unwrap_or(u32::MAX),
        text: kept.join("\n"),
        truncated: byte_truncated || line_truncated,
    }
}

fn truncate_utf8_boundary(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

// --- PowerShell ---

fn extract_powershell_guidance(text: &str) -> EntryGuidance {
    let Some(param_body) = find_top_level_param_body(text) else {
        return EntryGuidance::None;
    };
    let help = parse_powershell_parameter_help(text);
    let mut trimmed_chunks: Vec<&str> = split_top_level_commas(param_body);
    // Attach same-line trailing comments placed immediately after a comma (`$WhatIf, # Note`) to the preceding chunk.
    let mut trailing_comments: Vec<Option<&str>> = vec![None; trimmed_chunks.len()];
    for index in 0..trimmed_chunks.len().saturating_sub(1) {
        if let Some((comment, rest)) = take_leading_same_line_comment(trimmed_chunks[index + 1]) {
            trailing_comments[index] = Some(comment);
            trimmed_chunks[index + 1] = rest;
        }
    }
    let mut parameters = Vec::new();
    for (chunk, trailing_after_comma) in trimmed_chunks.into_iter().zip(trailing_comments) {
        if let Some(parameter) = parse_powershell_parameter(chunk, trailing_after_comma, &help) {
            parameters.push(parameter);
        }
    }
    if parameters.is_empty() {
        EntryGuidance::None
    } else {
        EntryGuidance::PowerShell { parameters }
    }
}

/// Extracts a `# ...` comment that begins on the same line right after a comma, returning `(comment, remainder)`.
fn take_leading_same_line_comment(chunk: &str) -> Option<(&str, &str)> {
    let bytes = chunk.as_bytes();
    let mut index = 0;
    while index < bytes.len() && matches!(bytes[index], b' ' | b'\t') {
        index += 1;
    }
    if index >= bytes.len() || bytes[index] != b'#' {
        return None;
    }
    let start = index + 1;
    while index < bytes.len() && bytes[index] != b'\n' && bytes[index] != b'\r' {
        index += 1;
    }
    let comment = chunk[start..index].trim();
    (!comment.is_empty()).then_some((comment, &chunk[index..]))
}

fn parse_powershell_parameter_help(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut rest = text;
    while let Some((_, after_start)) = rest.split_once("<#") {
        let (inside, after_end) = after_start.split_once("#>").unwrap_or((after_start, ""));
        let lines: Vec<&str> = inside.lines().collect();
        let mut index = 0;
        while index < lines.len() {
            if let Some((keyword, arg)) = help_keyword(lines[index])
                && keyword.eq_ignore_ascii_case("PARAMETER")
                && let Some(name) = arg.split_whitespace().next()
            {
                let start = index + 1;
                let mut end = start;
                while end < lines.len() && help_keyword(lines[end]).is_none() {
                    end += 1;
                }
                let description = join_comment_lines(lines[start..end].iter().copied());
                if !description.is_empty() {
                    map.entry(name.to_ascii_lowercase()).or_insert(description);
                }
                index = end;
                continue;
            }
            index += 1;
        }
        rest = after_end;
    }
    map
}

fn help_keyword(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim().strip_prefix('.')?;
    let (word, rest) = match trimmed.find(char::is_whitespace) {
        Some(split) => (&trimmed[..split], trimmed[split..].trim()),
        None => (trimmed, ""),
    };
    (!word.is_empty() && word.chars().all(|ch| ch.is_ascii_alphabetic())).then_some((word, rest))
}

/// Finds the body inside a script's top-level `param(...)` block, ignoring nested functions/classes/strings.
fn find_top_level_param_body(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let mut index = 0;
    loop {
        index = skip_ps_trivia(bytes, index);
        if index >= bytes.len() {
            return None;
        }
        // Skip top-level `using ...` lines.
        if let Some(after_using) = match_keyword_ci(bytes, index, b"using") {
            let mut next = after_using;
            while next < bytes.len() && bytes[next] != b'\n' {
                next += 1;
            }
            index = next;
            continue;
        }
        // Skip top-level attributes such as `[CmdletBinding()]` or `[OutputType([string])]`.
        if bytes[index] == b'[' {
            let end = find_matching_delim(bytes, index, b'[', b']')?;
            index = end + 1;
            continue;
        }
        if let Some(after_param) = match_keyword_ci(bytes, index, b"param") {
            let paren = skip_ps_trivia(bytes, after_param);
            if paren < bytes.len() && bytes[paren] == b'(' {
                let end = find_matching_delim(bytes, paren, b'(', b')')?;
                return Some(&text[paren + 1..end]);
            }
        }
        // Any other statement before `param` means the script has no top-level parameter block.
        return None;
    }
}

fn skip_ps_trivia(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() {
        let byte = bytes[index];
        if byte.is_ascii_whitespace() {
            index += 1;
            continue;
        }
        if byte == b'<' && index + 1 < bytes.len() && bytes[index + 1] == b'#' {
            index = skip_ps_block_comment(bytes, index);
            continue;
        }
        if byte == b'#' {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        break;
    }
    index
}

fn skip_ps_block_comment(bytes: &[u8], start: usize) -> usize {
    let mut index = start + 2;
    while index + 1 < bytes.len() {
        if bytes[index] == b'#' && bytes[index + 1] == b'>' {
            return index + 2;
        }
        index += 1;
    }
    bytes.len()
}

fn skip_ps_single_quoted(bytes: &[u8], start: usize) -> usize {
    let mut index = start + 1;
    while index < bytes.len() {
        if bytes[index] == b'\'' {
            if index + 1 < bytes.len() && bytes[index + 1] == b'\'' {
                index += 2;
                continue;
            }
            return index + 1;
        }
        index += 1;
    }
    bytes.len()
}

fn skip_ps_double_quoted(bytes: &[u8], start: usize) -> usize {
    let mut index = start + 1;
    while index < bytes.len() {
        if bytes[index] == b'`' && index + 1 < bytes.len() {
            index += 2;
            continue;
        }
        if bytes[index] == b'"' {
            return index + 1;
        }
        index += 1;
    }
    bytes.len()
}

fn find_matching_delim(bytes: &[u8], start: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut index = start;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\'' {
            index = skip_ps_single_quoted(bytes, index);
            continue;
        }
        if byte == b'"' {
            index = skip_ps_double_quoted(bytes, index);
            continue;
        }
        if byte == b'<' && index + 1 < bytes.len() && bytes[index + 1] == b'#' {
            index = skip_ps_block_comment(bytes, index);
            continue;
        }
        if byte == b'#' {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        if byte == open {
            depth += 1;
        } else if byte == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}

fn match_keyword_ci(bytes: &[u8], index: usize, keyword: &[u8]) -> Option<usize> {
    let end = index + keyword.len();
    if end > bytes.len() || !bytes[index..end].eq_ignore_ascii_case(keyword) {
        return None;
    }
    if end < bytes.len() {
        let next = bytes[end];
        if next.is_ascii_alphanumeric() || next == b'_' || next == b'-' {
            return None;
        }
    }
    Some(end)
}

fn split_top_level_commas(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut parts = Vec::new();
    let mut start = 0;
    let mut index = 0;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\'' {
            index = skip_ps_single_quoted(bytes, index);
            continue;
        }
        if byte == b'"' {
            index = skip_ps_double_quoted(bytes, index);
            continue;
        }
        if byte == b'<' && index + 1 < bytes.len() && bytes[index + 1] == b'#' {
            index = skip_ps_block_comment(bytes, index);
            continue;
        }
        if byte == b'#' {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        match byte {
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b'[' => bracket += 1,
            b']' => bracket = bracket.saturating_sub(1),
            b'{' => brace += 1,
            b'}' => brace = brace.saturating_sub(1),
            b',' if paren == 0 && bracket == 0 && brace == 0 => {
                parts.push(&text[start..index]);
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    parts.push(&text[start..]);
    parts
}

fn parse_powershell_parameter(
    chunk: &str,
    trailing_after_comma: Option<&str>,
    help: &HashMap<String, String>,
) -> Option<PowerShellParameter> {
    let bytes = chunk.as_bytes();
    let mut index = 0;
    let mut comments: Vec<&str> = Vec::new();
    let mut attributes: Vec<&str> = Vec::new();

    // Consume leading comments and `[...]` attribute/type brackets before `$Name`.
    loop {
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() {
            return None;
        }
        if bytes[index] == b'<' && index + 1 < bytes.len() && bytes[index + 1] == b'#' {
            let end = skip_ps_block_comment(bytes, index);
            let inner = chunk[index + 2..end.saturating_sub(2)].trim();
            if !inner.is_empty() {
                comments.push(inner);
            }
            index = end;
            continue;
        }
        if bytes[index] == b'#' {
            let start = index + 1;
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            let inner = chunk[start..index].trim();
            if !inner.is_empty() {
                comments.push(inner);
            }
            continue;
        }
        if bytes[index] == b'[' {
            let end = find_matching_delim(bytes, index, b'[', b']')?;
            attributes.push(chunk[index + 1..end].trim());
            index = end + 1;
            continue;
        }
        break;
    }

    if bytes[index] != b'$' {
        return None;
    }
    index += 1;
    let name = if index < bytes.len() && bytes[index] == b'{' {
        let start = index + 1;
        let end = chunk[start..].find('}')? + start;
        let parsed = chunk[start..end].trim();
        index = end + 1;
        parsed
    } else {
        let start = index;
        while index < bytes.len()
            && (bytes[index].is_ascii_alphanumeric()
                || bytes[index] == b'_'
                || bytes[index] == b'-')
        {
            index += 1;
        }
        &chunk[start..index]
    };
    if name.is_empty() {
        return None;
    }

    let rest = &chunk[index..];
    let (default_value, trailing_comment) = parse_ps_default_and_comment(rest);
    if let Some(comment) = trailing_comment.or(trailing_after_comma) {
        comments.push(comment);
    }

    let mut mandatory = false;
    let mut type_name: Option<String> = None;
    for attr in attributes {
        let head = attr
            .split(['(', '['])
            .next()
            .unwrap_or(attr)
            .trim()
            .to_ascii_lowercase();
        if head == "parameter"
            && let Some(inside) = attr
                .split_once('(')
                .map(|(_, after)| after.rsplit_once(')').map_or(after, |(inner, _)| inner))
        {
            for item in split_top_level_commas(inside) {
                let item = item.trim();
                if item.eq_ignore_ascii_case("mandatory") {
                    mandatory = true;
                } else if let Some((key, value)) = item.split_once('=')
                    && key.trim().eq_ignore_ascii_case("mandatory")
                {
                    let rhs = value.trim();
                    mandatory = !(rhs.eq_ignore_ascii_case("$false") || rhs == "0");
                }
            }
            continue;
        }
        if is_ps_metadata_attribute(&head) {
            continue;
        }
        type_name = Some(attr.to_owned());
    }

    let (kind, cleaned_type) = match type_name.as_deref() {
        Some(raw)
            if raw.eq_ignore_ascii_case("switch")
                || raw.eq_ignore_ascii_case("system.management.automation.switchparameter") =>
        {
            (PowerShellParameterKind::Switch, None)
        }
        Some(raw) => (PowerShellParameterKind::Value, Some(raw.to_owned())),
        None => (PowerShellParameterKind::Value, None),
    };

    let description = help.get(&name.to_ascii_lowercase()).cloned().or_else(|| {
        let joined = join_comment_lines(comments);
        (!joined.is_empty()).then_some(joined)
    });

    Some(PowerShellParameter {
        name: name.to_owned(),
        kind,
        type_name: cleaned_type,
        default_value,
        description,
        mandatory,
    })
}

fn is_ps_metadata_attribute(lower_name: &str) -> bool {
    matches!(
        lower_name,
        "parameter"
            | "alias"
            | "supportswildcards"
            | "cmdletbinding"
            | "outputtype"
            | "argumentcompleter"
            | "psdefaultvalue"
            | "credential"
            | "obsolete"
    ) || lower_name.starts_with("validate")
        || lower_name.starts_with("allow")
}

fn parse_ps_default_and_comment(rest: &str) -> (Option<String>, Option<&str>) {
    let bytes = rest.as_bytes();
    let mut index = 0;
    let mut default_start = None;
    let mut comment = None;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;

    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\'' {
            index = skip_ps_single_quoted(bytes, index);
            continue;
        }
        if byte == b'"' {
            index = skip_ps_double_quoted(bytes, index);
            continue;
        }
        if byte == b'<' && index + 1 < bytes.len() && bytes[index + 1] == b'#' {
            let end = skip_ps_block_comment(bytes, index);
            let inner = rest[index + 2..end.saturating_sub(2)].trim();
            if comment.is_none() && !inner.is_empty() {
                comment = Some(inner);
            }
            index = end;
            continue;
        }
        if byte == b'#' {
            let value_end = index;
            let inner = rest[index + 1..].lines().next().unwrap_or_default().trim();
            if comment.is_none() && !inner.is_empty() {
                comment = Some(inner);
            }
            let default_value = default_start.and_then(|start| {
                let text = rest[start..value_end].trim();
                (!text.is_empty()).then(|| text.to_owned())
            });
            return (default_value, comment);
        }
        match byte {
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b'[' => bracket += 1,
            b']' => bracket = bracket.saturating_sub(1),
            b'{' => brace += 1,
            b'}' => brace = brace.saturating_sub(1),
            b'=' if default_start.is_none() && paren == 0 && bracket == 0 && brace == 0 => {
                default_start = Some(index + 1);
            }
            _ => {}
        }
        index += 1;
    }

    let default_value = default_start.and_then(|start| {
        let text = rest[start..].trim();
        (!text.is_empty()).then(|| text.to_owned())
    });
    (default_value, comment)
}

// --- Batch ---

fn extract_batch_guidance(text: &str) -> EntryGuidance {
    let mut slots: [Option<Option<String>>; 9] = std::array::from_fn(|_| None);
    let mut has_star = false;

    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if is_batch_comment(trimmed) {
            continue;
        }
        if let Some((label, slot)) = infer_batch_set_label(trimmed) {
            let entry = slots[slot].get_or_insert(None);
            if entry.is_none() {
                *entry = Some(label);
            }
        }
        let (line_slots, line_star) = scan_batch_positional_args(trimmed);
        for (slot, seen) in line_slots.into_iter().enumerate() {
            if seen {
                slots[slot].get_or_insert(None);
            }
        }
        if line_star {
            has_star = true;
        }
    }

    let mut hints = Vec::new();
    for (index, slot) in slots.into_iter().enumerate() {
        if let Some(label) = slot {
            hints.push(BatchParameterHint {
                token: format!("%{}", index + 1),
                label,
            });
        }
    }
    if has_star {
        hints.push(BatchParameterHint {
            token: "%*".to_owned(),
            label: None,
        });
    }

    if hints.is_empty() {
        EntryGuidance::None
    } else {
        EntryGuidance::Batch { hints }
    }
}

fn is_batch_comment(trimmed: &str) -> bool {
    if trimmed.starts_with("::") {
        return true;
    }
    let Some(prefix) = trimmed.get(..3) else {
        return false;
    };
    prefix.eq_ignore_ascii_case("rem")
        && trimmed
            .as_bytes()
            .get(3)
            .is_none_or(|byte| byte.is_ascii_whitespace())
}

fn infer_batch_set_label(trimmed: &str) -> Option<(String, usize)> {
    let line = trimmed.strip_prefix('@').unwrap_or(trimmed).trim_start();
    let after_set = match_keyword_ci(line.as_bytes(), 0, b"set")?;
    let rest = line[after_set..].trim_start();
    if rest.len() >= 2
        && rest.as_bytes()[0] == b'/'
        && matches!(rest.as_bytes()[1].to_ascii_lowercase(), b'p' | b'a')
    {
        return None;
    }
    let assignment = rest.strip_prefix('"').unwrap_or(rest);
    let (name, value) = assignment.split_once('=')?;
    let name = name.trim();
    if name.is_empty()
        || !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return None;
    }
    let (slots, _) = scan_batch_positional_args(value);
    let first_slot = slots.into_iter().position(|seen| seen)?;
    Some((name.to_owned(), first_slot))
}

fn scan_batch_positional_args(line: &str) -> ([bool; 9], bool) {
    let bytes = line.as_bytes();
    let mut slots = [false; 9];
    let mut has_star = false;
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] != b'%' {
            index += 1;
            continue;
        }
        // Skip doubled/escaped percents (`%%a`, `%%~1`, `%%1`).
        let run_start = index;
        while index < bytes.len() && bytes[index] == b'%' {
            index += 1;
        }
        if index - run_start >= 2 || index >= bytes.len() {
            continue;
        }

        let had_tilde = bytes[index] == b'~';
        let mut cursor = if had_tilde { index + 1 } else { index };
        if had_tilde {
            while cursor < bytes.len()
                && matches!(
                    bytes[cursor].to_ascii_lowercase(),
                    b'f' | b'd' | b'p' | b'n' | b'x' | b's' | b'a' | b't' | b'z'
                )
            {
                cursor += 1;
            }
        }
        if cursor >= bytes.len() {
            continue;
        }
        let target = bytes[cursor];
        if (b'1'..=b'9').contains(&target) {
            let next = bytes.get(cursor + 1).copied();
            if !next.is_some_and(|ch| ch.is_ascii_digit() || (!had_tilde && ch == b'%')) {
                slots[(target - b'1') as usize] = true;
                index = cursor + 1;
                continue;
            }
        } else if !had_tilde && target == b'*' {
            has_star = true;
            index = cursor + 1;
            continue;
        }
    }

    (slots, has_star)
}

// --- Registry ---

fn extract_registry_guidance(text: &str) -> EntryGuidance {
    let Ok(reg) = parse_registry(text) else {
        return EntryGuidance::None;
    };
    if reg.operations.is_empty() {
        return EntryGuidance::None;
    }
    let total_changes = u32::try_from(reg.operations.len()).unwrap_or(u32::MAX);
    let changes = reg
        .operations
        .into_iter()
        .take(MAX_REGISTRY_CHANGES)
        .map(|operation| match operation {
            Operation::Key { key } => RegistryChangeSummary {
                action: RegistryChangeAction::CreateKey,
                key: key.to_string(),
                value_name: None,
                value_data: None,
            },
            Operation::DeleteKey { key } => RegistryChangeSummary {
                action: RegistryChangeAction::DeleteKey,
                key: key.to_string(),
                value_name: None,
                value_data: None,
            },
            Operation::SetValue { key, name, value } => RegistryChangeSummary {
                action: RegistryChangeAction::SetValue,
                key: key.to_string(),
                value_name: Some(name),
                value_data: Some(truncate_chars(&value.readable(), MAX_REGISTRY_VALUE_CHARS)),
            },
            Operation::DeleteValue { key, name } => RegistryChangeSummary {
                action: RegistryChangeAction::DeleteValue,
                key: key.to_string(),
                value_name: Some(name),
                value_data: None,
            },
        })
        .collect();
    EntryGuidance::Registry {
        changes,
        total_changes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_powershell_params_and_help_comments() {
        let script = r#"<#
.SYNOPSIS
Removes a git worktree cleanly.

.PARAMETER Worktree
Path to the worktree folder.

.PARAMETER TargetDir
Optional destination directory.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string]$Worktree,
    [switch]$WhatIf, # Preview only.
    [Parameter(Mandatory = $false)]
    [string]$TargetDir = "C:\Out", # Trailing note
    [int]$Retries = 3
)
Write-Host $Worktree
"#;
        let EntryGuidance::PowerShell { parameters } =
            extract_guidance(ProviderId::PowerShell, script)
        else {
            panic!("expected PowerShell guidance");
        };
        assert_eq!(parameters.len(), 4);
        assert_eq!(
            parameters[0],
            PowerShellParameter {
                name: "Worktree".into(),
                kind: PowerShellParameterKind::Value,
                type_name: Some("string".into()),
                default_value: None,
                description: Some("Path to the worktree folder.".into()),
                mandatory: true,
            }
        );
        assert_eq!(
            parameters[1],
            PowerShellParameter {
                name: "WhatIf".into(),
                kind: PowerShellParameterKind::Switch,
                type_name: None,
                default_value: None,
                description: Some("Preview only.".into()),
                mandatory: false,
            }
        );
        assert_eq!(
            parameters[2],
            PowerShellParameter {
                name: "TargetDir".into(),
                kind: PowerShellParameterKind::Value,
                type_name: Some("string".into()),
                default_value: Some(r#""C:\Out""#.into()),
                description: Some("Optional destination directory.".into()),
                mandatory: false,
            }
        );
        assert_eq!(parameters[3].name, "Retries");
        assert_eq!(parameters[3].default_value.as_deref(), Some("3"));
        assert!(!parameters[3].mandatory);
    }

    #[test]
    fn ignores_powershell_params_inside_nested_functions() {
        let script = r#"
Write-Host "Top level statement"
function Helper {
    param([string]$Inner)
    Write-Host $Inner
}
"#;
        assert_eq!(
            extract_guidance(ProviderId::PowerShell, script),
            EntryGuidance::None
        );
    }

    #[test]
    fn extracts_batch_positional_hints_and_ignores_noise() {
        let script = r#"@echo off
rem Usage: tool.cmd %3
:: Another comment mentioning %4
set "installDir=%~1"
set mode=%2
cd /d "%~dp0"
for %%a in (1 2 3) do echo %%a %%1
echo %PATH%
call "%~dp0helper.cmd" %*
"#;
        assert_eq!(
            extract_guidance(ProviderId::Batch, script),
            EntryGuidance::Batch {
                hints: vec![
                    BatchParameterHint {
                        token: "%1".into(),
                        label: Some("installDir".into()),
                    },
                    BatchParameterHint {
                        token: "%2".into(),
                        label: Some("mode".into()),
                    },
                    BatchParameterHint {
                        token: "%*".into(),
                        label: None,
                    },
                ],
            }
        );
    }

    #[test]
    fn summarizes_registry_operations_and_caps_count() {
        let mut lines = vec![
            "Windows Registry Editor Version 5.00".to_owned(),
            String::new(),
            r"[HKEY_CURRENT_USER\Software\Example\Empty]".to_owned(),
            r"[-HKEY_CURRENT_USER\Software\Example\Old]".to_owned(),
            r"[HKEY_CURRENT_USER\Software\Example\App]".to_owned(),
            r#"@="DefaultText""#.to_owned(),
            r#""Removed"=-"#.to_owned(),
        ];
        for i in 0..30 {
            lines.push(format!(r#""Item{i}"=dword:{i:08x}"#));
        }
        let EntryGuidance::Registry {
            changes,
            total_changes,
        } = extract_guidance(ProviderId::Registry, &lines.join("\r\n"))
        else {
            panic!("expected Registry guidance");
        };
        assert_eq!(total_changes, 34);
        assert_eq!(changes.len(), MAX_REGISTRY_CHANGES);
        assert_eq!(changes[0].action, RegistryChangeAction::CreateKey);
        assert_eq!(changes[1].action, RegistryChangeAction::DeleteKey);
        assert_eq!(changes[2].action, RegistryChangeAction::SetValue);
        assert_eq!(changes[2].value_name.as_deref(), Some(""));
        assert_eq!(changes[2].value_data.as_deref(), Some("DefaultText"));
        assert_eq!(changes[3].action, RegistryChangeAction::DeleteValue);
        assert_eq!(changes[3].value_name.as_deref(), Some("Removed"));
    }

    #[test]
    fn enforces_source_preview_line_and_byte_limits() {
        let many_lines = (1..=220)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\r\n");
        let preview = source_preview_from_text(&many_lines);
        assert_eq!(preview.line_count, MAX_PREVIEW_LINES as u32);
        assert!(preview.truncated);
        assert!(!preview.text.contains('\r'));

        let long_line = "a".repeat(MAX_PREVIEW_BYTES + 100);
        let byte_preview = source_preview_from_text(&long_line);
        assert_eq!(byte_preview.line_count, 1);
        assert!(byte_preview.truncated);
        assert_eq!(byte_preview.text.len(), MAX_PREVIEW_BYTES);
    }

    #[test]
    fn inspect_file_handles_utf16_bom_and_missing_files() {
        let folder = tempfile::tempdir().unwrap();
        let missing = folder.path().join("nope.ps1");
        assert_eq!(
            inspect_file(&missing, ProviderId::PowerShell),
            (EntryGuidance::None, None)
        );

        let reg_path = folder.path().join("test.reg");
        let content = "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_CURRENT_USER\\Software\\ShireiTest]\r\n\"Enabled\"=dword:00000001\r\n";
        let mut bytes = vec![0xFF, 0xFE];
        for unit in content.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        std::fs::write(&reg_path, bytes).unwrap();

        let (guidance, preview) = inspect_file(&reg_path, ProviderId::Registry);
        let preview = preview.unwrap();
        assert!(!preview.truncated);
        assert!(preview.text.contains("Enabled"));
        assert!(matches!(
            guidance,
            EntryGuidance::Registry {
                total_changes: 1,
                ..
            }
        ));
    }
}
