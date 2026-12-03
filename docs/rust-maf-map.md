# Rust MAF map

This is a quick reference to the **current learning-project subset**. It is
not a map of every feature in Microsoft Agent Framework. The editable visual
map is [rust-maf-map.excalidraw](./rust-maf-map.excalidraw); the Mermaid
diagrams below are rendered in VS Code's Markdown preview and on GitHub.

## If you remember only one thing

**Agent runs a turn. Session remembers turns. Message is one turn. Content is
what a turn contains. ChatClient is the model-call boundary.**

The Azure code maps request/response data and can build and send a
`reqwest::Request`. Sending has been tested only against a local loopback
server; the Azure adapter does not implement `ChatClient`.

## Main types and relationships

```mermaid
classDiagram
direction LR

class Agent {
  -client: C
  -instructions: Option~String~
  +new(client, instructions)
  +run(input, session)
}

class ChatClient {
  +get_response(messages, instructions)
}
<<interface>> ChatClient

class FakeChatClient {
  -reply: String
  +new(reply)
}

class AgentSession {
  -id: String
  -history: Vec~Message~
  +new()
  +id()
  +history()
  +to_json()
  +from_json(json)
}

class ChatResponse {
  -messages: Vec~Message~
  -response_id: Option~String~
  +new(messages)
  +text()
  +messages()
  +response_id()
  +set_response_id(response_id)
}

class Message {
  -role: String
  -contents: Vec~Content~
  -author_name: Option~String~
  -message_id: Option~String~
  +new(role, texts, author_name, message_id)
  +from_contents(...)
  +role()
  +contents()
  +author_name()
  +message_id()
  +text()
}

class Content {
  +Text
  +FunctionCall
  +FunctionResult
  +TextReasoning
}
<<enumeration>> Content

class Annotation {
  +citation
}
<<enumeration>> Annotation

class ClientError {
  +Unavailable
  +EmptyInput
}
<<enumeration>> ClientError

class AzureOpenAIConfig {
  -endpoint: String
  -deployment: String
  +new(endpoint, deployment)
  +endpoint()
  +deployment()
  +build_request_body(messages, instructions)
  +build_http_request(messages, instructions, api_key, bearer_token)
  +build_http_request_with_token_provider(messages, instructions, api_key)
  +send_http_request(messages, instructions, api_key)
  +parse_response(response)
}

class AzureOpenAIRequestError {
  +EmptyInput
  +UnsupportedRole
  +UnsupportedContent
  +AnnotatedText
  +Json
}
<<enumeration>> AzureOpenAIRequestError

class AzureOpenAIConfigError {
  +EmptyEndpoint
  +EmptyDeployment
}
<<enumeration>> AzureOpenAIConfigError

class ChatResponseInput {
  -kind: optional string
  -messages: optional message list
  -response_id: optional string
}

Agent *-- ChatClient : owns client C
Agent --> AgentSession : reads and updates
ChatClient ..> ChatResponse : returns
ChatClient ..> ClientError : can return
FakeChatClient ..|> ChatClient : implements
AgentSession "1" *-- "0..*" Message : owns history
ChatResponse "1" *-- "0..*" Message : owns reply messages
Message "1" *-- "0..*" Content : owns contents
Content ..> Annotation : Text may carry citations
ChatResponse ..> ChatResponseInput : deserializes through
AzureOpenAIConfig ..> Message : maps
AzureOpenAIConfig ..> ChatResponse : parses provider JSON
AzureOpenAIConfig ..> AzureOpenAIConfigError : constructor can return
AzureOpenAIConfig ..> AzureOpenAIRequestError : can return
```

`Agent<C: ChatClient>` means the agent is written to use any type that
implements the `ChatClient` trait. Today, `FakeChatClient` implements it.
`AzureOpenAIConfig` is **not wired into this trait yet**.

The arrow with a filled diamond means the left-hand type owns the values in
its vector. The dotted relationship to `ChatResponseInput` is different: that
private struct is only a Serde helper used when reading response JSON.

## Follow one normal agent turn

```mermaid
flowchart LR
  Input["input: &str"] --> Agent["Agent::run"]
  Session["AgentSession<br/>history: Vec&lt;Message&gt;"] --> Agent
  Agent -->|"history + user Message + instructions"| Client["ChatClient::get_response"]
  Client -->|"Ok(ChatResponse) or Err(ClientError)"| Agent
  Agent -->|"on success: save user + reply messages"| Session
```

In plain language:

1. `Agent::run` rejects blank user input.
2. It turns the input string into a user `Message`.
3. It sends the old session history plus the new user message to the client.
4. It keeps the new conversation in a temporary list until the client succeeds.
5. On success, it replaces the session history with the user and reply messages.
6. On failure, it returns an error and leaves the original session unchanged.

`ChatResponse` is the response envelope. It contains reply messages and an
optional response ID. `ChatResponse::text()` joins message text with newlines
and trims whitespace at the outside. `AgentSession` stores the conversation
messages; it does not store the whole response envelope or its response ID.
The private `ChatResponseInput` helper reads response JSON, and the conversion
accepts a missing message list as empty while checking a supplied type tag.

## Follow one message into its data

```text
Message
  role: String                 who spoke, such as "user" or "assistant"
  contents: Vec<Content>       an ordered list of content items
    Text                       text, with optional citation annotations
    FunctionCall               a requested function and its call ID
    FunctionResult             result data and its call ID
    TextReasoning              optional reasoning-related text
```

`Message::new(role, vec_of_strings, ...)` is the shortcut for ordinary text.
It converts each string into `Content::Text`. Use `Message::from_contents`
when you need a specific content variant. `Message::text()` joins ordinary
Text items with spaces; it does not turn calls, results, reasoning, or
citation metadata into answer text.

| Content variant | Data it carries |
| --- | --- |
| `Text` | `text: String`; `annotations: Option<Vec<Annotation>>` |
| `FunctionCall` | `call_id: String`; `name: String`; optional JSON `arguments` |
| `FunctionResult` | `call_id: String`; optional JSON `result`; optional `items: Vec<Content>` |
| `TextReasoning` | optional `text: String` |

`Content::text()` returns `Some(text)` only for `Text`; it returns `None` for
the other variants.

The current citation subset is:

```text
Content::Text {
    text: String,
    annotations: Option<Vec<Annotation>>
}

Annotation::citation { title: Option<String>, url: Option<String> }
```

`ChatResponse` is serialized with the `"type": "chat_response"` tag. Its
private `ChatResponseInput` helper is only for deserialization: the incoming
type is optional, a missing `messages` list becomes empty, and a different
nonempty type tag is rejected.

`Content` and `Annotation` also serialize with a `"type"` tag and
snake_case variant names. The core `Message` struct itself has no Serde type
tag; the Azure request builder adds `"type": "message"` when it creates the
provider JSON item.

The mapper accepts no annotations (`None` or an empty list) and rejects a
nonempty list for now. It does not silently erase citations.

## Separate path: Azure request and response mapping

```mermaid
flowchart LR
  Args["&[Message] + Option&lt;&str&gt; instructions"] --> Builder["AzureOpenAIConfig::build_request_body"]
  Config["AzureOpenAIConfig<br/>endpoint + deployment"] --> Builder
  Builder -->|"Ok"| Body["serde_json::Value<br/>JSON request body"]
  Builder -->|"Err"| Error["AzureOpenAIRequestError"]
  Body --> RequestBuilder["AzureOpenAIConfig::build_http_request"]
  Config --> RequestBuilder
  Auth["Optional API key + bearer token"] --> RequestBuilder
  RequestBuilder -->|"Ok"| Request["reqwest::Request<br/>prepared, not sent"]
  RequestBuilder -->|"Err"| HttpError["String error"]
```

The builder currently handles this deliberate first subset:

| Input | Request JSON |
| --- | --- |
| User Text | Message content type `input_text` |
| Assistant Text history | Message content type `output_text`, with `annotations: []` |
| `Some(instructions)` | Top-level `instructions` field, including `Some("")` |
| `None` instructions | No `instructions` field |
| Empty-content messages | Skipped; `EmptyInput` if no prepared items remain |
| Role other than user or assistant | `UnsupportedRole` |
| Unsupported content or nonempty citation annotations | Explicit request error |

Every mapped message also has `"type": "message"` and its `role`. The
configured deployment becomes the top-level `"model"`. The endpoint is used
to build the request URL and is **not** part of the JSON body.

The configuration constructor rejects exactly empty endpoint or deployment
strings using `AzureOpenAIConfigError`. It does not validate whitespace or
the full endpoint URL.

The JSON builder creates the request body. The HTTP request builder combines
that body with the endpoint route and optional authentication headers, preferring
the bearer token when both a token and API key are provided, and using the
`api-key` header when only an API key is supplied. It returns a prepared
`reqwest::Request`; it does not acquire or refresh tokens, send HTTP, read a
provider response, or implement `ChatClient`. It removes trailing `/`
characters from the configured endpoint before appending the Responses route.
The reqwest JSON helper serializes the JSON value into the request body and
sets `Content-Type: application/json`. It returns an error when both
credential arguments are `None`, preferring a bearer token when present and
falling back to the API-key header. The offline test
`http_request_serializes_the_request_body` parses the prepared request's bytes
as JSON and compares them with the mapper output. All 39 HTTP request/response
tests passed at 5.5.6. `http_request_propagates_body_mapping_error` confirms
the builder returns body-mapping failures as a prefixed string; all 40 request
tests passed at 5.5.7. `http_request_rejects_invalid_endpoint_url` verifies
that reqwest rejects a nonempty malformed URL; all 41 request tests pass. The
`http_request_rejects_invalid_api_key_header_value` test confirms reqwest
rejects an invalid header value. At the 5.5 checkpoint, all 42 request tests
and all 138 project tests passed, completing the offline request-builder
subset. Section 5.6 is complete: the stored callback takes precedence over
an API key, provider errors propagate without fallback, API-key-only auth
works when no callback is configured, missing credentials return an error,
and each request calls the provider afresh. At the 5.6 checkpoint, all 47
Azure request/response tests and all 143 project tests passed. Python's
`AzureTokenProvider` is a `Callable` alias, not a trait.
Section 5.7.1 adds `send_http_request`: its focused test passes after sending
one request to a local loopback server. It returns a raw `reqwest::Response`
and maps transport failures to strings; HTTP status handling and response
parsing remain separate work. Section 5.7.2 verifies that a token-provider
failure is propagated through the send method before URL validation or
sending. Section 5.7.3 verifies a transport error when a local server closes
without sending an HTTP response. Section 5.7.4 verifies that the raw sender
preserves a received HTTP 400 status and body; this is not a successful model
response. Section 5.7.5 verifies that `get_chat_response` rejects an HTTP 400
even when its body resembles a successful model response. Section 5.7.6
verifies that a successful HTTP response passes through JSON parsing and the
response mapper, preserving the assistant text and response ID. Section 5.7.7
verifies that malformed JSON after HTTP 200 returns the JSON parse error.
Section 5.7.8 verifies that provider failure code and message reach the caller
through the mapper. At the 5.7 checkpoint all 151 project tests pass offline.
Next, 5.8 prepares an explicitly ignored Azure live smoke test; no live call
has been made.
The separate parser reads a provider response JSON value.

### Mapping a response

```mermaid
flowchart LR
  Json["Provider response JSON"] --> Parser["AzureOpenAIConfig::parse_response"]
  Parser -->|"Ok"| Reply["ChatResponse<br/>assistant messages + response ID"]
  Parser -->|"Err"| ParseError["String error"]
```

For the current text-only subset, `parse_response` requires a string response
ID and an `output` array. It accepts output messages with a string message ID,
role `assistant`, and `output_text` content with string text and an empty
annotations array. It rejects unsupported output kinds, content kinds,
non-assistant roles, and nonempty annotations with an error. When `output`
is empty, it returns one empty assistant message without a message ID.

The parser keeps response and message IDs separate. Two messages with distinct
IDs are tested in order. Other response metadata is not preserved, and parity
for repeated or missing message IDs is not established. The parser currently
ignores response status, so a failed response with empty output can appear
successful. It is not complete provider-schema validation; its errors are
currently `String` values.

`ClientError` belongs to the agent/client boundary. `AzureOpenAIRequestError`
belongs to request mapping; response mapping currently returns a `String`.
The sender converts reqwest transport errors to strings, and the local
connection-closure test covers that path. The sender returns raw HTTP error
responses; higher-level HTTP status handling is not implemented yet.

## Rust notation cheat sheet

| Notation | Say it as | Example from this project |
| --- | --- | --- |
| `Vec<T>` | An ordered growable list of `T` values | `Vec<Message>` is a list of messages |
| `Option<T>` | Maybe one `T`: `Some(value)` or `None` | `Option<String>` is optional instructions |
| `Result<T, E>` | Either success `Ok(T)` or error `Err(E)` | `Result<ChatResponse, ClientError>` |
| `&T` | Borrow and read a value without taking ownership | `&Message` |
| `&[T]` | Borrow a read-only list | `&[Message]` |
| `&str` | Borrowed string text | `message.role() -> &str` |
| `C: ChatClient` | `C` must implement the `ChatClient` contract | The client type used by `Agent<C>` |

## What can be imported from the crate

The crate root re-exports `Agent`, `ChatClient`, `ClientError`,
`FakeChatClient`, `AgentSession`, `ChatResponse`, `Message`, `Content`,
`Annotation`, `AzureOpenAIConfig`, `AzureOpenAIConfigError`, and
`AzureOpenAIRequestError`. `ChatResponseInput` and `FailingClient` are
internal helpers, not part of that public list.
`FakeChatClient` returns a configured assistant-text reply; the
crate-private `FailingClient` exists to exercise the client-error path.

## How engineers keep this straight

Software engineers do **not** memorize every class and field. They use maps
like this, type names, tests, IDE symbol navigation, and small traces through
the code. When you get lost, ask:

1. **Who is coordinating?** `Agent`.
2. **Where is history kept?** `AgentSession`.
3. **What is one turn made of?** `Message` and its `Content`.
4. **Where does the model-call promise live?** `ChatClient`.
5. **Is the Azure code connected to the agent yet?** No. It can send a request,
   verified against a local server, but does not implement `ChatClient`.

Then follow one arrow or one test at a time. This map should change as the
project changes; it is a navigation aid, not something you need to memorize.
