// //// Neoffice — added file (no upstream equivalent): the wire protocol between an editor and Nora.

use serde_json::{Value, json};

use crate::context::PageContext;
use crate::error::NoraError;

/// Starts a conversation, or resumes one, and posts its first message.
pub const START_OR_RESUME_THREAD: &str = "/api/method/nora.api.chat.start_or_resume_thread";
/// Posts a follow-up message in an existing conversation.
pub const POST_MESSAGE: &str = "/api/method/nora.api.chat.post_message";
/// Reads the replies buffered for a conversation.
pub const GET_MESSAGES: &str = "/api/method/nora.api.chat.get_messages";
/// Pops the actions Nora queued for the client of a conversation (one-shot, kept five minutes).
pub const GET_ACTIONS: &str = "/api/method/nora.api.chat.get_browser_actions";
/// Answers an observation Nora asked for, by its `callback_id` (kept one minute).
pub const RECEIVE_OBSERVATION: &str = "/api/method/nora.api.page_observation.receive_observation";
/// The person's yes or no on a card that waits for it in the pane (a letter to make the company's template): the only
/// card a pane answers, through a door of its own that refuses any other (`nora.api.cards.confirm_template`).
pub const CONFIRM_TEMPLATE: &str = "/api/method/nora.api.cards.confirm_template";
/// The person's answer to any other card that waits for them in the pane: a mailbox to write an e-mail draft from,
/// chosen among those shared with them ([`Card::choices`]), or no. Through a door of its own that answers only the cards
/// a pane may answer (`nora.api.cards.answer_in_pane`); a template card keeps [`CONFIRM_TEMPLATE`], which every server
/// that makes one has.
pub const ANSWER_IN_PANE: &str = "/api/method/nora.api.cards.answer_in_pane";
/// Turns what the person said into words (`nora.api.stt.transcribe`). The server method takes a multipart form; a pane's
/// calls are JSON, so the host (the Drive's page, Neodesk) takes the recording as base64 in [`transcribe_body`] and makes the
/// form itself, with the person's own credentials. A host that has no such door says so by not offering dictation.
pub const STT_TRANSCRIBE: &str = "/api/method/nora.api.stt.transcribe";
/// The largest recording a pane hands the server, as base64: three minutes at the rate the pane asks of the
/// browser (64 kbit/s) are 1.9 MB; the hosts
/// refuse a call over 4 MB.
pub const MAX_AUDIO_BASE64: usize = 3_000_000;
/// The largest PDF a pane hands Nora (`doc_export_pdf`, for an e-mail draft): sent in base64, a third more, through
/// a page that refuses a call over 4 MB; the server takes no more either (`neoffice_theme.letters.mail`).
pub const MAX_PDF_BYTES: usize = 2_500_000;
/// The largest document a pane hands Nora in its own format (`doc_export_file`, for an e-mail draft): the same road
/// as the PDF, the same limit.
pub const MAX_FILE_BYTES: usize = MAX_PDF_BYTES;
/// The most choices a card offers the pane (mailboxes to write from): more are not shown.
pub const MAX_CARD_CHOICES: usize = 8;

/// What the gateway answers at once, in the user's language, when a request is handed to a business
/// desk ("Je transmets votre demande à votre pôle…"); the desk's real answer lands 10 to 70 seconds
/// later in the same conversation. A client that waits for "the reply" must skip these, or the ack
/// becomes the reply and the answer is never shown. Lowercase, narrow on purpose (a broad word also
/// matches a real answer). Mirrors the server's own list (`nora.utils.routing_ack.ACK_ANCHORS`); a
/// host that has the live one (`frappe.boot.nora_ack_anchors`) passes it in `SessionConfig`.
pub const ACK_ANCHORS: &[&str] = &[
    "je confie",
    "m'en occupe",
    "je m'en charge",
    "je m'occupe",
    "je transmets",
    "je transfère",
    "réponse dans un instant",
    "je reviens vers vous",
    "ich leite ihre anfrage",
    "ich melde mich gleich",
    "inoltro la sua richiesta",
    "torno subito da lei",
    "i'm passing this to your",
    "i'll be right back with you",
];

/// The body of the call that opens a conversation. `block: 0` because an editor polls; the default
/// would hold the request until Nora answers.
pub fn start_thread_body(message: &str, context: &PageContext) -> Value {
    json!({ "message": message, "context": context.to_json_string(), "tts_active": 0, "block": 0 })
}

/// The body of a follow-up message.
pub fn post_message_body(thread_id: &str, message: &str, context: &PageContext) -> Value {
    json!({ "thread_id": thread_id, "message": message, "context": context.to_json_string(), "tts_active": 0, "block": 0 })
}

/// The body of `get_messages` and `get_browser_actions`.
pub fn thread_body(thread_id: &str) -> Value {
    json!({ "thread_id": thread_id })
}

/// The body of the call that turns a recording into words: the recording (base64), its type (`audio/webm`…) and the
/// language it is spoken in (two letters: the server's engine has no automatic detection).
pub fn transcribe_body(audio_base64: &str, mime: &str, language: &str) -> Value {
    json!({ "audio_base64": audio_base64, "mime": mime, "language": language })
}

/// What the speech engine writes when it heard nothing: on silence or room noise it answers with the credits of the
/// subtitled videos it learnt from (seen on osiris, 06.10.2026: « Sous-titrage Société Radio-Canada » for a silent
/// recording). Such a transcript is no dictation. The same list the Neoffice app keeps (`utils/dictation.ts`).
pub fn is_phantom_transcript(text: &str) -> bool {
    let said: String = text.trim().to_lowercase().trim_end_matches(|c: char| matches!(c, '.' | '!' | '?' | '…') || c.is_whitespace()).to_string();
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    if said.is_empty() {
        return true;
    }
    let starts = |prefix: &str| said.starts_with(prefix);
    let is = |whole: &str| said == whole;
    starts("sous-titrage ")
        || starts("sous titrage ")
        || is("sous-titres réalisés par la communauté d'amara.org")
        || is("sous-titres realisés par la communauté d'amara.org")
        || is("merci d'avoir regardé")
        || is("merci d'avoir regardé cette vidéo")
        || is("abonnez-vous")
        || is("abonnez-vous à la chaîne")
        || is("abonnez vous")
        || is("thank you for watching")
        || is("thanks for watching")
        || is("subtitles by the amara.org community")
}

/// The body of `receive_observation`.
pub fn observation_body(callback_id: &str, observation: &Value) -> Value {
    json!({ "callback_id": callback_id, "observation": observation })
}

/// What an editor answers when Nora asked for something and the action went well.
pub fn observation_ok(result: Value) -> Value {
    json!({ "kind": "document", "ok": true, "result": result })
}

/// What an editor answers when it could not or would not do what Nora asked.
pub fn observation_error(message: &str) -> Value {
    json!({ "kind": "document", "ok": false, "error": message })
}

/// The body of the person's answer to a card ([`CONFIRM_TEMPLATE`]).
pub fn card_answer_body(token: &str, approve: bool) -> Value {
    json!({ "token": token, "action": if approve { "approve" } else { "reject" } })
}

/// The body of the person's choice on a card ([`ANSWER_IN_PANE`]): one of its [`Card::choices`], by its id.
pub fn card_choice_body(token: &str, choice: &str) -> Value {
    json!({ "token": token, "action": "approve", "choice": choice })
}

/// The body of the person's no to a card answered through [`ANSWER_IN_PANE`].
pub fn card_refusal_body(token: &str) -> Value {
    json!({ "token": token, "action": "reject" })
}

/// What an editor answers to [`DocActionKind::ExportFile`]: the open document in its own format, as it is now (unsaved
/// changes included), `{ name, data, size }` with `data` in base64; refused when empty or past [`MAX_FILE_BYTES`].
pub fn file_result(name: &str, bytes: &[u8]) -> Result<Value, String> {
    if bytes.is_empty() {
        return Err("the document could not be written in its format".into());
    }
    if bytes.len() > MAX_FILE_BYTES {
        return Err("the document is too large to go with an e-mail made by Nora: the person joins it from NeoMail".into());
    }
    Ok(json!({ "name": name, "data": base64(bytes), "size": bytes.len() }))
}

/// What an editor answers to [`DocActionKind::ExportPdf`]: the PDF it made of the open document, `{ name, data, size }`
/// with `data` in base64; refused past [`MAX_PDF_BYTES`] or when it is not a PDF.
pub fn pdf_result(name: &str, bytes: &[u8]) -> Result<Value, String> {
    if !bytes.starts_with(b"%PDF-") {
        return Err("the document could not be made into a PDF".into());
    }
    if bytes.len() > MAX_PDF_BYTES {
        return Err("the document's PDF is too large to go with an e-mail made by Nora: export it with File, Export, PDF".into());
    }
    Ok(json!({ "name": name, "data": base64(bytes), "size": bytes.len() }))
}

/// Standard base64 with padding (RFC 4648 §4).
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], chunk.get(1).copied().unwrap_or(0), chunk.get(2).copied().unwrap_or(0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        let sextet = |shift: u32| char::from(ALPHABET[((n >> shift) & 0x3f) as usize]);
        out.push(sextet(18));
        out.push(sextet(12));
        out.push(if chunk.len() > 1 { sextet(6) } else { '=' });
        out.push(if chunk.len() > 2 { sextet(0) } else { '=' });
    }
    out
}

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    System,
    Other,
}

/// One message of the conversation, as shown in the panel.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatMessage {
    pub role: Role,
    /// What the panel shows: the message without the machine block Nora may end it with.
    pub text: String,
    /// Follow-up questions Nora suggests with the reply (four at most).
    pub followups: Vec<String>,
    /// The reply carries manual pages and says nothing itself: an addition to an answer, never the answer.
    pub sources_only: bool,
    /// When the server buffered the reply, in epoch seconds. A reply stamped after a send is new.
    pub ts: Option<f64>,
    /// The message as Nora sent it, for whatever the panel learns to show later.
    pub raw: Value,
}

impl ChatMessage {
    /// A message the user just typed.
    pub fn user(text: impl Into<String>) -> Self {
        let text = text.into();
        ChatMessage { role: Role::User, raw: json!({ "role": "user", "text": text }), text, followups: Vec::new(), sources_only: false, ts: None }
    }

    /// Reads one buffered message. Nora's replies carry `role`, `author`, `content` and `text`, the
    /// last two the same; the text is read as the desk's chat reads it: `content`, else `text`, else
    /// `body`, a list of parts being joined. A machine block at the end is taken out of it.
    pub fn from_json(value: &Value) -> Self {
        let role = match value.get("role").and_then(Value::as_str) {
            Some("user") => Role::User,
            Some("assistant") => Role::Assistant,
            Some("system") => Role::System,
            _ => Role::Other,
        };
        let block = split_nora_block(&content_of(value));
        ChatMessage {
            role,
            text: block.text,
            followups: block.followups,
            sources_only: block.sources_only,
            ts: value.get("ts").and_then(Value::as_f64),
            raw: value.clone(),
        }
    }
}

/// The text of a buffered message, as the desk's chat reads it.
fn content_of(value: &Value) -> String {
    for key in ["content", "text", "body"] {
        match value.get(key) {
            Some(Value::String(text)) if !text.is_empty() => return text.clone(),
            Some(Value::Array(parts)) => {
                let joined: Vec<&str> = parts
                    .iter()
                    .filter_map(|part| part.get("content").or_else(|| part.get("text")).and_then(Value::as_str))
                    .filter(|text| !text.is_empty())
                    .collect();
                if !joined.is_empty() {
                    return joined.join("\n");
                }
            }
            _ => {}
        }
    }
    String::new()
}

struct NoraBlock {
    text: String,
    followups: Vec<String>,
    sources_only: bool,
}

/// Nora may end a reply with a machine block, a ```` ```nora ```` fence or a `<!-- nora: … -->`
/// comment holding JSON with result cards, follow-up questions and manual pages for the desk. The
/// panel shows the text without it. A block that isn't valid JSON stays in the text, as on the desk.
fn split_nora_block(text: &str) -> NoraBlock {
    let plain = || NoraBlock { text: text.to_string(), followups: Vec::new(), sources_only: false };
    // ASCII lowercasing keeps every byte offset, so what is found here cuts the original too.
    let lower = text.to_ascii_lowercase();
    let Some((start, inner, end)) = find_fence(&lower).or_else(|| find_comment(&lower)) else {
        return plain();
    };
    let Ok(Value::Object(data)) = serde_json::from_str::<Value>(text[inner.0..inner.1].trim()) else {
        return plain();
    };
    let stripped = format!("{}{}", &text[..start], &text[end..]).trim().to_string();
    let followups = data
        .get("followups")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).take(4).map(str::to_string).collect())
        .unwrap_or_default();
    let has_sources = data.get("sources").and_then(Value::as_array).is_some_and(|list| !list.is_empty());
    NoraBlock { sources_only: has_sources && stripped.is_empty(), text: stripped, followups }
}

/// `( start of the block, (start, end) of its JSON, end of the block )` for a ```` ```nora ```` fence.
fn find_fence(lower: &str) -> Option<(usize, (usize, usize), usize)> {
    let start = lower.find("```nora")?;
    let after = start + "```nora".len();
    let inner_start = after + (lower[after..].len() - lower[after..].trim_start().len());
    let close = lower[inner_start..].find("```")? + inner_start;
    Some((start, (inner_start, close), close + 3))
}

/// The same for a `<!-- nora: … -->` comment.
fn find_comment(lower: &str) -> Option<(usize, (usize, usize), usize)> {
    for (start, _) in lower.match_indices("<!--") {
        let after = start + 4;
        let inner = lower[after..].trim_start();
        let Some(rest) = inner.strip_prefix("nora:") else { continue };
        let inner_start = lower.len() - rest.len();
        let Some(close) = lower[inner_start..].find("-->") else { continue };
        return Some((start, (inner_start, inner_start + close), inner_start + close + 3));
    }
    None
}

/// The conversation id in the answer of `start_or_resume_thread`.
pub fn parse_thread_id(message: &Value) -> Result<String, NoraError> {
    thread_id_of(message).ok_or_else(|| NoraError::Malformed("no `thread_id` in the answer".into()))
}

/// The server time of a send, in epoch seconds: `start_or_resume_thread` and `post_message` return it
/// so that a client keeps the replies stamped after it instead of counting positions in a buffer that
/// a cache clear can empty (a clear once hid an answer that was the only message left).
pub fn sent_at_of(message: &Value) -> Option<f64> {
    message.get("sent_at").and_then(Value::as_f64)
}

/// When each action of a read of the queue (`get_browser_actions`) was queued, in the order of its actions, and the
/// server's time of the read, both by the server's clock (epoch seconds): how long each action waited for the editor.
/// An older server says neither (`None`s).
pub fn waits_of(message: &Value) -> (Vec<Option<f64>>, Option<f64>) {
    let queued = message.get("queued_at").and_then(Value::as_array).map(|list| list.iter().map(Value::as_f64).collect()).unwrap_or_default();
    (queued, message.get("now").and_then(Value::as_f64))
}

/// When the oldest action of a queue that expired before the editor read it was queued (the server's clock): the
/// editor ran nothing then (a tab in the background, a computer asleep). `None` when no queue expired unread.
pub fn missed_of(message: &Value) -> Option<f64> {
    message.get("missed").and_then(Value::as_f64)
}

/// To whom the server addressed one action of the queue: the conversation, which is one pane's thread (`for_thread`),
/// and the Drive file of that conversation's document (`for_document`), as its page context names it. A person with two
/// editors open holds two conversations at once, and an action addressed to the other's is refused
/// ([`crate::NoraSession`]). An action the server did not address (a server older than 24.10) has neither.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Addressee {
    pub thread: Option<String>,
    pub document: Option<String>,
}

/// The addressee of each action in the answer of `get_browser_actions`, in the order of [`parse_actions`].
pub fn addressees_of(message: &Value) -> Vec<Addressee> {
    let text = |action: &Value, key: &str| action.get(key).and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_string);
    message
        .get("actions")
        .and_then(Value::as_array)
        .map(|list| list.iter().map(|action| Addressee { thread: text(action, "for_thread"), document: text(action, "for_document") }).collect())
        .unwrap_or_default()
}

/// Whether work still goes on for the conversation, as the server says with `get_messages` (`work`): `(open, at)`, the
/// server time of the delivery that said it. The agent's answer may only hand over to a pole, whose card and result
/// come minutes later; a pane reads on while it is open. `None` from a server that says nothing of it.
pub fn work_of(message: &Value) -> Option<(bool, f64)> {
    let work = message.get("work")?;
    Some((work.get("open").and_then(Value::as_bool)?, work.get("at").and_then(Value::as_f64)?))
}

/// The server time at which the action queue of `get_browser_actions` was last filled.
pub fn queued_at_of(message: &Value) -> Option<f64> {
    message.get("timestamp").and_then(Value::as_f64)
}

/// The conversation id of any answer that carries one (`post_message` may change it).
pub fn thread_id_of(message: &Value) -> Option<String> {
    message.get("thread_id").and_then(Value::as_str).filter(|id| !id.is_empty()).map(str::to_string)
}

/// The replies and the action cards in the answer of `get_messages`.
pub fn parse_messages(message: &Value) -> (Vec<ChatMessage>, Vec<Value>) {
    let replies = message.get("messages").and_then(Value::as_array).map(|list| list.iter().map(ChatMessage::from_json).collect()).unwrap_or_default();
    let cards = message.get("cards").and_then(Value::as_array).cloned().unwrap_or_default();
    (replies, cards)
}

/// A card Nora's tools leave in the conversation (`nora.api.cards`): a document made (« Ouvrir dans NeoDoc »), an
/// e-mail draft (« Ouvrir le brouillon »), a proposal the person confirms (a letter to make the company's template).
/// Made by the server's code, never by the model; what it opens is checked again where it is opened.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub token: String,
    /// `Document`, `Template`, `Email`, `Dunning`.
    pub kind: String,
    /// `Pending`, `Approved`, `Executed`, `Failed`, `Rejected`, `Expired`.
    pub status: String,
    pub title: String,
    /// The conversation it was made in; empty when the server is older than the field.
    pub conversation: String,
    /// Where its Open leads (`editor_url`), as the server wrote it.
    pub open_url: Option<String>,
    /// The words of its Open, in the person's language (« Ouvrir le brouillon »).
    pub open_label: Option<String>,
    /// What it proposes, in a sentence.
    pub summary: Option<String>,
    pub confirm_label: Option<String>,
    pub refuse_label: Option<String>,
    /// What came of it, once answered (« Le modèle de lettre de … est maintenant … »).
    pub result: Option<String>,
    /// What the person picks from, when the card asks for a choice rather than a yes (the mailboxes shared with them,
    /// to write a draft from): one button each, and the card's no. Empty for a yes-or-no card.
    pub choices: Vec<CardChoice>,
}

/// One answer a card offers ([`Card::choices`]): what the server is told (`id`) and what the button says.
#[derive(Debug, Clone, PartialEq)]
pub struct CardChoice {
    pub id: String,
    pub label: String,
}

impl Card {
    /// Reads one card of `get_messages`; `None` without a token or a kind.
    pub fn from_json(value: &Value) -> Option<Card> {
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()).map(str::to_string);
        let payload = value.get("payload").cloned().unwrap_or(Value::Null);
        Some(Card {
            token: text(value, "token")?,
            kind: text(value, "kind")?,
            status: text(value, "status").unwrap_or_default(),
            title: text(value, "title").unwrap_or_default(),
            conversation: text(value, "conversation_id").unwrap_or_default(),
            open_url: text(&payload, "editor_url"),
            open_label: text(&payload, "open_label"),
            summary: text(&payload, "summary"),
            confirm_label: text(&payload, "confirm_label"),
            refuse_label: text(&payload, "refuse_label"),
            // A card shared as it was made says « shared »: nothing to tell the person.
            result: text(value, "result").filter(|r| r != "shared"),
            choices: payload
                .get("choices")
                .and_then(Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(|choice| Some(CardChoice { id: text(choice, "id")?, label: text(choice, "label")? }))
                        .take(MAX_CARD_CHOICES)
                        .collect()
                })
                .unwrap_or_default(),
        })
    }

    /// Whether it waits for the person in the pane, still pending: a letter template to confirm (yes or no), an
    /// appointment to put in their calendar (yes or no: an `Event` card, made from an e-mail), a mailbox to write a draft
    /// from (one of its [`Card::choices`], or no). The pane answers no other card: an e-mail waiting to leave is the
    /// desk's to send, and a mailbox card without a choice is nothing to answer.
    pub fn awaits_the_person(&self) -> bool {
        self.status == "Pending" && (self.kind == "Template" || self.kind == "Event" || (self.kind == "Mailbox" && !self.choices.is_empty()))
    }

    /// The door the pane answers it through: [`CONFIRM_TEMPLATE`] for a template, [`ANSWER_IN_PANE`] for the others.
    pub fn answer_path(&self) -> &'static str {
        if self.kind == "Template" { CONFIRM_TEMPLATE } else { ANSWER_IN_PANE }
    }
}

/// The actions in the answer of `get_browser_actions`.
pub fn parse_actions(message: &Value) -> Vec<RemoteAction> {
    message.get("actions").and_then(Value::as_array).map(|list| list.iter().map(RemoteAction::from_json).collect()).unwrap_or_default()
}

/// One command of a `doc_batch`.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandCall {
    pub command: String,
    pub params: Value,
}

/// What Nora asks an editor to do in the open document. The names follow the tools of the
/// editors' own MCP servers (`execute`, `batch`, `select_text`, `type_text`, `get_text` and
/// `inspect_document`, `render_page`, `save_document`), so the same vocabulary drives a document
/// headless on a server and one open in a window.
#[derive(Debug, Clone, PartialEq)]
pub enum DocActionKind {
    /// Read the document: text, structure, selection.
    Observe,
    /// Run one editor command with its parameters.
    Execute { command: String, params: Value },
    /// Run several commands in order.
    Batch { commands: Vec<CommandCall> },
    /// Select the n-th occurrence of some text.
    SelectText { text: String, occurrence: u32 },
    /// Type at the caret, replacing the selection.
    TypeText { text: String, paragraphs: bool },
    /// Render a page to a picture, to look at the result.
    RenderPage { page: u32, scale: f64 },
    /// Save the document. Always confirmed by the user first.
    Save,
    /// Undo the last change. Never sent by Nora: the panel's Undo button asks for it.
    Undo,
    /// Open the print dialog on the document, as the editor lays it out (its PDF). The dialog is the person's yes:
    /// nothing reaches a printer before they confirm in it.
    Print,
    /// Make the document's PDF and hand it to Nora ([`pdf_result`]), who joins it to an e-mail DRAFT in the
    /// person's mailbox; nothing is sent.
    ExportPdf,
    /// Write the document in its own format, as it is now, and hand it to Nora ([`file_result`]), who joins it to an
    /// e-mail DRAFT in the person's mailbox; nothing is sent, and nothing is saved.
    ExportFile,
}

impl DocActionKind {
    /// Whether it can change the document (and so deserves an Undo).
    pub fn modifies(&self) -> bool {
        matches!(self, DocActionKind::Execute { .. } | DocActionKind::Batch { .. } | DocActionKind::TypeText { .. })
    }

    /// Whether it does something with the document Nora may then say is done: a change, a save, a print, a file handed
    /// over for an e-mail draft. A reading is not one.
    pub fn acts(&self) -> bool {
        self.modifies() || matches!(self, DocActionKind::Save | DocActionKind::Print | DocActionKind::ExportPdf | DocActionKind::ExportFile)
    }

    /// What the action is, for a line that says what Nora is doing ([`Activity`]).
    pub fn activity(&self) -> Activity {
        match self {
            DocActionKind::Observe | DocActionKind::RenderPage { .. } => Activity::Reading,
            DocActionKind::Execute { .. }
            | DocActionKind::Batch { .. }
            | DocActionKind::SelectText { .. }
            | DocActionKind::TypeText { .. }
            | DocActionKind::Undo => Activity::Writing,
            DocActionKind::Save | DocActionKind::Print | DocActionKind::ExportPdf | DocActionKind::ExportFile => Activity::Handing,
        }
    }

    /// A short sentence for the panel ("Run `format.bold`").
    pub fn summary(&self) -> String {
        match self {
            DocActionKind::Observe => "Read the document".into(),
            DocActionKind::Execute { command, .. } => format!("Run `{command}`"),
            DocActionKind::Batch { commands } => format!("Run {} commands", commands.len()),
            DocActionKind::SelectText { text, .. } => format!("Select \"{}\"", shorten(text)),
            DocActionKind::TypeText { text, .. } => format!("Type \"{}\"", shorten(text)),
            DocActionKind::RenderPage { page, .. } => format!("Look at page {page}"),
            DocActionKind::Save => "Save the document".into(),
            DocActionKind::Undo => "Undo the last change".into(),
            DocActionKind::Print => "Print the document".into(),
            DocActionKind::ExportPdf => "Make the document's PDF".into(),
            DocActionKind::ExportFile => "Hand over the document's file".into(),
        }
    }
}

fn shorten(text: &str) -> String {
    let mut short: String = text.chars().take(40).collect();
    if text.chars().count() > 40 {
        short.push('…');
    }
    short
}

/// What Nora is doing while a turn runs, for the panel's line under the conversation (« Nora is reading the document… »).
/// `Thinking` is the time she spends away from the document: the model, the server's desks, a reply on its way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Activity {
    #[default]
    Thinking,
    /// Reading the document or looking at a page of it.
    Reading,
    /// Changing it: a command, a selection, typing.
    Writing,
    /// Saving it, printing it, handing a file over.
    Handing,
}

/// A document action and the observation id Nora is waiting on, if it is.
#[derive(Debug, Clone, PartialEq)]
pub struct DocAction {
    pub callback_id: Option<String>,
    pub kind: DocActionKind,
}

/// One entry of the queue Nora fills for the client of a conversation.
#[derive(Debug, Clone, PartialEq)]
pub enum RemoteAction {
    /// A `doc_*` action.
    Doc(DocAction),
    /// Anything else, the desk's page actions (`dom_click`, `navigate`…) included: an editor is one
    /// canvas and has no elements to click. If Nora waits on an answer it gets an error.
    Unsupported { action: String, callback_id: Option<String>, reason: String },
}

impl RemoteAction {
    /// Reads one queued action; a malformed one becomes [`RemoteAction::Unsupported`] with the reason.
    pub fn from_json(value: &Value) -> Self {
        let action = value.get("action").and_then(Value::as_str).unwrap_or_default().to_string();
        let callback_id = value.get("callback_id").and_then(Value::as_str).filter(|id| !id.is_empty()).map(str::to_string);
        let unsupported =
            |reason: &str| RemoteAction::Unsupported { action: action.clone(), callback_id: callback_id.clone(), reason: reason.into() };
        let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
        let params = |v: &Value| v.get("params").cloned().filter(|p| !p.is_null()).unwrap_or_else(|| json!({}));
        let kind = match action.as_str() {
            "doc_observe" => DocActionKind::Observe,
            "doc_execute" => match text("command").filter(|c| !c.is_empty()) {
                Some(command) => DocActionKind::Execute { command, params: params(value) },
                None => return unsupported("missing `command`"),
            },
            "doc_batch" => {
                let commands: Vec<CommandCall> = value
                    .get("commands")
                    .and_then(Value::as_array)
                    .map(|list| {
                        list.iter()
                            .filter_map(|entry| {
                                let command = entry.get("command").and_then(Value::as_str).filter(|c| !c.is_empty())?;
                                Some(CommandCall { command: command.to_string(), params: params(entry) })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if commands.is_empty() {
                    return unsupported("`commands` is empty");
                }
                DocActionKind::Batch { commands }
            }
            "doc_select_text" => match text("text").filter(|t| !t.is_empty()) {
                Some(text) => DocActionKind::SelectText {
                    text,
                    occurrence: value.get("occurrence").and_then(Value::as_u64).unwrap_or(1).clamp(1, u64::from(u32::MAX)) as u32,
                },
                None => return unsupported("missing `text`"),
            },
            "doc_type_text" => match text("text") {
                Some(text) => DocActionKind::TypeText { text, paragraphs: value.get("paragraphs").and_then(Value::as_bool).unwrap_or(false) },
                None => return unsupported("missing `text`"),
            },
            "doc_render_page" => DocActionKind::RenderPage {
                page: value.get("page").and_then(Value::as_u64).unwrap_or(1).clamp(1, u64::from(u32::MAX)) as u32,
                scale: value.get("scale").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.1, 4.0),
            },
            "doc_save" => DocActionKind::Save,
            "doc_print" => DocActionKind::Print,
            "doc_export_pdf" => DocActionKind::ExportPdf,
            "doc_export_file" => DocActionKind::ExportFile,
            _ => return unsupported("not a document action"),
        };
        RemoteAction::Doc(DocAction { callback_id, kind })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{AppKind, DocumentInfo};

    fn ctx() -> PageContext {
        PageContext::editor(AppKind::Word, DocumentInfo::named("devis.docx"))
    }

    #[test]
    fn request_bodies_have_the_shape_of_the_chat_api() {
        let start = start_thread_body("Bonjour", &ctx());
        assert_eq!(start["message"], "Bonjour");
        assert_eq!(start["block"], 0);
        assert!(start["context"].as_str().is_some_and(|c| c.contains("\"app\":\"word\"")));
        assert!(start.get("thread_id").is_none());
        let post = post_message_body("t1", "Suite", &ctx());
        assert_eq!(post["thread_id"], "t1");
        assert_eq!(thread_body("t1"), json!({"thread_id": "t1"}));
        assert_eq!(
            observation_body("c1", &observation_ok(json!(1))),
            json!({"callback_id": "c1", "observation": {"kind": "document", "ok": true, "result": 1}})
        );
        assert_eq!(observation_error("no")["ok"], false);
    }

    #[test]
    fn reads_replies_with_text_or_content() {
        let message = json!({"messages": [{"role": "assistant", "author": "assistant", "content": "Bonjour", "text": "Bonjour !"}, {"role": "assistant", "content": "Seulement le contenu"}, {"role": "tool"}], "cards": [{"id": 1}]});
        let (replies, cards) = parse_messages(&message);
        assert_eq!(replies.len(), 3);
        assert_eq!(replies[0].text, "Bonjour", "content first, as the desk's chat reads it");
        assert_eq!(replies[1].text, "Seulement le contenu");
        assert_eq!((replies[2].role, replies[2].text.as_str()), (Role::Other, ""));
        assert_eq!(cards.len(), 1);
        assert_eq!(parse_messages(&json!({})), (Vec::new(), Vec::new()));
    }

    #[test]
    fn each_action_says_to_whom_it_is_addressed() {
        let message = json!({"actions": [
            {"action": "doc_observe", "callback_id": "c1", "for_thread": "t1", "for_document": "f1"},
            {"action": "doc_save", "callback_id": "c2", "for_thread": "t1", "for_document": null},
            {"action": "doc_save", "callback_id": "c3"},
            {"action": "doc_save", "callback_id": "c4", "for_thread": "", "for_document": 7}
        ]});
        let to =
            |thread: Option<&str>, document: Option<&str>| Addressee { thread: thread.map(str::to_string), document: document.map(str::to_string) };
        assert_eq!(addressees_of(&message), vec![to(Some("t1"), Some("f1")), to(Some("t1"), None), to(None, None), to(None, None)]);
        assert_eq!(addressees_of(&message).len(), parse_actions(&message).len());
        assert!(addressees_of(&json!({"success": true})).is_empty());
    }

    #[test]
    fn the_work_still_open_is_read_from_the_replies_answer() {
        assert_eq!(work_of(&json!({"messages": [], "work": {"open": true, "at": 1001.5}})), Some((true, 1001.5)));
        assert_eq!(work_of(&json!({"messages": [], "work": {"open": false, "at": 7}})), Some((false, 7.0)));
        assert_eq!(work_of(&json!({"messages": []})), None);
        assert_eq!(work_of(&json!({"work": {"open": true}})), None);
    }

    #[test]
    fn thread_ids_are_read_from_the_answers() {
        assert_eq!(parse_thread_id(&json!({"thread_id": "t9", "run_id": null})), Ok("t9".to_string()));
        assert!(parse_thread_id(&json!({"success": true})).is_err());
        assert_eq!(thread_id_of(&json!({"thread_id": ""})), None);
    }

    #[test]
    fn reads_every_document_action() {
        let actions = parse_actions(&json!({"actions": [
            {"action": "doc_observe", "callback_id": "c1"},
            {"action": "doc_execute", "command": "format.bold", "params": {"x": 1}},
            {"action": "doc_batch", "commands": [{"command": "a"}, {"command": "b", "params": {"n": 2}}, {"nothing": true}]},
            {"action": "doc_select_text", "text": "Total", "occurrence": 2},
            {"action": "doc_type_text", "text": "Bonjour", "paragraphs": true},
            {"action": "doc_render_page", "page": 3, "scale": 9.0},
            {"action": "doc_save", "callback_id": "c2"}
        ]}));
        let kinds: Vec<&DocActionKind> = actions.iter().filter_map(|a| if let RemoteAction::Doc(d) = a { Some(&d.kind) } else { None }).collect();
        assert_eq!(kinds.len(), 7);
        assert_eq!(kinds[0], &DocActionKind::Observe);
        assert_eq!(kinds[1], &DocActionKind::Execute { command: "format.bold".into(), params: json!({"x": 1}) });
        assert_eq!(
            kinds[2],
            &DocActionKind::Batch {
                commands: vec![CommandCall { command: "a".into(), params: json!({}) }, CommandCall { command: "b".into(), params: json!({"n": 2}) }]
            }
        );
        assert_eq!(kinds[3], &DocActionKind::SelectText { text: "Total".into(), occurrence: 2 });
        assert_eq!(kinds[4], &DocActionKind::TypeText { text: "Bonjour".into(), paragraphs: true });
        assert_eq!(kinds[5], &DocActionKind::RenderPage { page: 3, scale: 4.0 });
        assert_eq!(kinds[6], &DocActionKind::Save);
        assert!(matches!(&actions[0], RemoteAction::Doc(DocAction { callback_id: Some(id), .. }) if id == "c1"));
    }

    #[test]
    fn desk_actions_and_malformed_ones_are_unsupported_with_their_callback() {
        for (raw, reason) in [
            (json!({"action": "dom_click", "index": 3, "callback_id": "c5"}), "not a document action"),
            (json!({"action": "doc_execute", "callback_id": "c5"}), "missing `command`"),
            (json!({"action": "doc_batch", "commands": [], "callback_id": "c5"}), "`commands` is empty"),
            (json!({"action": "doc_select_text", "callback_id": "c5"}), "missing `text`"),
            (json!("nonsense"), "not a document action"),
        ] {
            match RemoteAction::from_json(&raw) {
                RemoteAction::Unsupported { reason: got, callback_id, .. } => {
                    assert_eq!(got, reason);
                    assert_eq!(callback_id.is_some(), raw.get("callback_id").is_some());
                }
                other => panic!("expected an unsupported action, got {other:?}"),
            }
        }
    }

    #[test]
    fn print_and_the_pdf_are_document_actions_that_change_nothing() {
        let actions = parse_actions(&json!({"actions": [
            {"action": "doc_print", "callback_id": "c1"},
            {"action": "doc_export_pdf", "callback_id": "c2"}
        ]}));
        assert!(matches!(&actions[0], RemoteAction::Doc(DocAction { kind: DocActionKind::Print, callback_id: Some(id) }) if id == "c1"));
        assert!(matches!(&actions[1], RemoteAction::Doc(DocAction { kind: DocActionKind::ExportPdf, .. })));
        assert!(!DocActionKind::Print.modifies() && !DocActionKind::ExportPdf.modifies());
        assert_eq!(DocActionKind::Print.summary(), "Print the document");
    }

    #[test]
    fn a_pdf_is_handed_in_base64_and_only_when_it_is_one_of_a_size_that_goes() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0xff, 0xfe, 0xfd, 0x00]), "//79AA==");
        let pdf = b"%PDF-1.7 x";
        let result = pdf_result("Lettre.pdf", pdf).unwrap();
        assert_eq!(result, json!({"name": "Lettre.pdf", "data": base64(pdf), "size": pdf.len()}));
        assert!(pdf_result("x.pdf", b"<html>").is_err());
        let mut large = b"%PDF-".to_vec();
        large.resize(MAX_PDF_BYTES + 1, b'0');
        assert!(pdf_result("x.pdf", &large).is_err());
        assert_eq!(card_answer_body("c1", true), json!({"token": "c1", "action": "approve"}));
        assert_eq!(card_answer_body("c1", false)["action"], "reject");
    }

    #[test]
    fn cards_are_read_with_what_they_open_and_what_they_wait_for() {
        let card = Card::from_json(&json!({
            "token": "c1", "kind": "Template", "status": "Pending", "title": "Modèle de lettre", "conversation_id": "t1",
            "result": null,
            "payload": {"summary": "« Lettre.docx » devient le modèle", "confirm_label": "Confirmer", "refuse_label": "Annuler"}
        }))
        .unwrap();
        assert!(card.awaits_the_person());
        assert_eq!((card.conversation.as_str(), card.confirm_label.as_deref()), ("t1", Some("Confirmer")));
        let document = Card::from_json(&json!({
            "token": "c2", "kind": "Document", "status": "Executed", "title": "Lettre · Régie", "result": "shared",
            "payload": {"editor_url": "/drive/f/abc", "open_label": "Ouvrir dans NeoDoc"}
        }))
        .unwrap();
        assert!(!document.awaits_the_person());
        assert_eq!(document.open_url.as_deref(), Some("/drive/f/abc"));
        assert_eq!(document.result, None, "« shared » says nothing to the person");
        let email = Card::from_json(&json!({"token": "c3", "kind": "Email", "status": "Pending"})).unwrap();
        assert!(!email.awaits_the_person(), "an e-mail waiting to leave is the desk's to send");
        assert!(Card::from_json(&json!({"kind": "Document"})).is_none());
        assert!(Card::from_json(&json!({"token": "c4"})).is_none());
    }

    #[test]
    fn the_file_of_the_document_is_a_document_action_handed_in_base64_within_the_limit() {
        let actions = parse_actions(&json!({"actions": [{"action": "doc_export_file", "callback_id": "c9"}]}));
        assert!(matches!(&actions[0], RemoteAction::Doc(DocAction { kind: DocActionKind::ExportFile, callback_id: Some(id) }) if id == "c9"));
        assert!(!DocActionKind::ExportFile.modifies());
        let xlsx = b"PK\x03\x04 workbook";
        assert_eq!(file_result("Ventes.xlsx", xlsx).unwrap(), json!({"name": "Ventes.xlsx", "data": base64(xlsx), "size": xlsx.len()}));
        assert!(file_result("Ventes.xlsx", b"").is_err());
        let large = vec![b'0'; MAX_FILE_BYTES + 1];
        assert!(file_result("Ventes.xlsx", &large).is_err());
    }

    #[test]
    fn a_mailbox_card_waits_for_one_of_its_choices_through_its_own_door() {
        let card = Card::from_json(&json!({
            "token": "m1", "kind": "Mailbox", "status": "Pending", "title": "Brouillon d'e-mail", "conversation_id": "t1",
            "payload": {"summary": "Depuis quelle boîte ?", "refuse_label": "Annuler", "choices": [
                {"id": "Bureau", "label": "Bureau (bureau@exemple.ch)"},
                {"id": "", "label": "sans id"},
                {"id": "Ventes"},
                "pas un objet",
                {"id": "Compta", "label": "Compta (compta@exemple.ch)"}
            ]}
        }))
        .unwrap();
        let ids: Vec<&str> = card.choices.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["Bureau", "Compta"], "a choice without an id or words is not one");
        assert!(card.awaits_the_person());
        assert_eq!(card.answer_path(), ANSWER_IN_PANE);
        let answered = Card { status: "Executed".into(), ..card.clone() };
        assert!(!answered.awaits_the_person());
        let empty = Card { choices: Vec::new(), ..card };
        assert!(!empty.awaits_the_person(), "a mailbox card without a choice is nothing to answer");
        let template = Card::from_json(&json!({"token": "c1", "kind": "Template", "status": "Pending"})).unwrap();
        assert_eq!(template.answer_path(), CONFIRM_TEMPLATE, "a template keeps the door every server has");
        // //// Neoffice — an appointment taken from an e-mail (23.10.2026): yes or no, through the pane's door.
        let event = Card::from_json(&json!({"token": "e1", "kind": "Event", "status": "Pending", "payload": {"confirm_label": "Ajouter"}})).unwrap();
        assert!(event.awaits_the_person() && event.choices.is_empty());
        assert_eq!(event.answer_path(), ANSWER_IN_PANE);
        let added = Card { status: "Executed".into(), ..event };
        assert!(!added.awaits_the_person());
        assert_eq!(card_choice_body("m1", "Bureau"), json!({"token": "m1", "action": "approve", "choice": "Bureau"}));
        assert_eq!(card_refusal_body("m1"), json!({"token": "m1", "action": "reject"}));
        let many: Vec<Value> = (0..20).map(|i| json!({"id": format!("b{i}"), "label": format!("Boîte {i}")})).collect();
        let crowded = Card::from_json(&json!({"token": "m2", "kind": "Mailbox", "status": "Pending", "payload": {"choices": many}})).unwrap();
        assert_eq!(crowded.choices.len(), MAX_CARD_CHOICES);
    }

    #[test]
    fn summaries_and_the_modifying_flag() {
        assert!(DocActionKind::TypeText { text: "x".into(), paragraphs: false }.modifies());
        assert!(!DocActionKind::Observe.modifies() && !DocActionKind::Save.modifies() && !DocActionKind::Undo.modifies());
        let long = "é".repeat(60);
        let summary = DocActionKind::TypeText { text: long, paragraphs: false }.summary();
        assert!(summary.ends_with("…\"") || summary.contains('…'));
        assert_eq!(DocActionKind::Execute { command: "format.bold".into(), params: json!({}) }.summary(), "Run `format.bold`");
    }

    #[test]
    fn a_machine_block_is_taken_out_of_the_text_and_gives_followups() {
        let fenced = json!({"role": "assistant", "text": "Voici le total.\n```nora\n{\"card\": {\"type\": \"kpi\"}, \"followups\": [\"a\", \"b\", \"c\", \"d\", \"e\"]}\n```"});
        let message = ChatMessage::from_json(&fenced);
        assert_eq!(message.text, "Voici le total.");
        assert_eq!(message.followups, vec!["a", "b", "c", "d"], "four at most");
        assert!(!message.sources_only);
        let commented = ChatMessage::from_json(&json!({"role": "assistant", "text": "Fait. <!-- NORA: {\"followups\": [\"Et après ?\"]} -->"}));
        assert_eq!(commented.text, "Fait.");
        assert_eq!(commented.followups, vec!["Et après ?"]);
        // Not valid JSON: left in the text, as on the desk.
        let broken = ChatMessage::from_json(&json!({"role": "assistant", "text": "Oui ```nora {oops} ```"}));
        assert_eq!(broken.text, "Oui ```nora {oops} ```");
        // Manual pages and nothing else.
        let sources = ChatMessage::from_json(&json!({"role": "assistant", "text": "```nora {\"sources\": [{\"title\": \"Aide\"}]} ```"}));
        assert!(sources.sources_only && sources.text.is_empty());
    }

    #[test]
    fn a_reply_may_be_a_list_of_parts_or_carry_its_text_under_another_key() {
        let parts = ChatMessage::from_json(&json!({"role": "assistant", "content": [{"text": "un"}, {"content": "deux"}, {"x": 1}]}));
        assert_eq!(parts.text, "un\ndeux");
        assert_eq!(ChatMessage::from_json(&json!({"role": "assistant", "body": "corps"})).text, "corps");
        assert_eq!(ChatMessage::from_json(&json!({"role": "assistant", "content": "", "text": "repli"})).text, "repli");
        assert_eq!(ChatMessage::from_json(&json!({})).text, "");
    }

    #[test]
    fn replies_carry_their_server_time_and_sends_return_theirs() {
        assert_eq!(ChatMessage::from_json(&json!({"role": "assistant", "text": "Oui", "ts": 1760000000.5})).ts, Some(1_760_000_000.5));
        assert_eq!(ChatMessage::from_json(&json!({"role": "assistant", "text": "Oui"})).ts, None);
        assert_eq!(sent_at_of(&json!({"thread_id": "t", "sent_at": 12.5})), Some(12.5));
        assert_eq!(sent_at_of(&json!({"thread_id": "t"})), None);
    }

    #[test]
    fn the_ack_anchors_are_lowercase_and_narrow() {
        for anchor in ACK_ANCHORS {
            assert_eq!(*anchor, anchor.to_lowercase());
        }
        // A real answer that merely mentions the current month is not an ack.
        let answer = "Le chiffre d'affaires du mois en cours est de 517 CHF.".to_lowercase();
        assert!(!ACK_ANCHORS.iter().any(|anchor| answer.contains(anchor)));
    }
}
