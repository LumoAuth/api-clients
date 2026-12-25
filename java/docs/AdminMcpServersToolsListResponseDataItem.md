

# AdminMcpServersToolsListResponseDataItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**name** | **String** |  |  [optional] |
|**state** | [**StateEnum**](#StateEnum) |  |  [optional] |
|**kind** | [**KindEnum**](#KindEnum) | One of the six kinds of the LumoAuth Guard. It decides which rule of the per-tool grants applies. It is the administrator&#39;s choice, else the kind that was stored when the definition was approved, else (never approved) the kind that the name says. |  [optional] |
|**suggestedKind** | [**SuggestedKindEnum**](#SuggestedKindEnum) | The kind that the name and the definition of the tool suggest now. It differs from &#x60;kind&#x60; when an administrator chose another kind, and for a tool that was approved under earlier name rules. |  [optional] |
|**grantable** | **Boolean** | False for a tool whose name is longer than 80 bytes of UTF-8, holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;, or holds a control character. Such a tool can never be granted, checked or approved. Rename it in the MCP server. |  [optional] |
|**notGrantableReason** | [**NotGrantableReasonEnum**](#NotGrantableReasonEnum) |  |  [optional] |
|**notGrantableMessage** | **String** |  |  [optional] |
|**effect** | [**EffectEnum**](#EffectEnum) | What a call of the tool meets right now, from the function that decides a call. &#x60;not_grantable&#x60;: the name can never be granted. &#x60;withheld&#x60;: tool pinning withholds the tool until its definition is approved. &#x60;block&#x60;, &#x60;everyone&#x60;, &#x60;ask&#x60;, &#x60;grant&#x60;: the rule for the tool&#39;s kind; a tool without an approved definition needs a grant unless its kind is blocked. Read it together with &#x60;tool_policy_enabled&#x60;: while per-tool grants are off, the server does not ask about a tool that is neither &#x60;not_grantable&#x60; nor &#x60;withheld&#x60;. |  [optional] |
|**ruleEffect** | [**RuleEffectEnum**](#RuleEffectEnum) | The rule for the tool&#39;s kind alone, without the name rule and tool pinning. |  [optional] |
|**approvedHash** | **String** |  |  [optional] |
|**waitingHash** | **String** |  |  [optional] |
|**present** | **Boolean** | Whether the last complete report listed the tool. |  [optional] |
|**firstSeenAt** | **OffsetDateTime** |  |  [optional] |
|**lastSeenAt** | **OffsetDateTime** |  |  [optional] |



## Enum: StateEnum

| Name | Value |
|---- | -----|
| APPROVED | &quot;approved&quot; |
| NEW | &quot;new&quot; |
| CHANGED | &quot;changed&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: KindEnum

| Name | Value |
|---- | -----|
| READ | &quot;read&quot; |
| WRITE | &quot;write&quot; |
| EXECUTE | &quot;execute&quot; |
| EXTERNAL | &quot;external&quot; |
| DESTRUCTIVE | &quot;destructive&quot; |
| ADMIN | &quot;admin&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: SuggestedKindEnum

| Name | Value |
|---- | -----|
| READ | &quot;read&quot; |
| WRITE | &quot;write&quot; |
| EXECUTE | &quot;execute&quot; |
| EXTERNAL | &quot;external&quot; |
| DESTRUCTIVE | &quot;destructive&quot; |
| ADMIN | &quot;admin&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: NotGrantableReasonEnum

| Name | Value |
|---- | -----|
| NAME_TOO_LONG | &quot;name_too_long&quot; |
| NAME_HAS_RESERVED_CHARACTER | &quot;name_has_reserved_character&quot; |
| NAME_HAS_CONTROL_CHARACTER | &quot;name_has_control_character&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: EffectEnum

| Name | Value |
|---- | -----|
| NOT_GRANTABLE | &quot;not_grantable&quot; |
| WITHHELD | &quot;withheld&quot; |
| BLOCK | &quot;block&quot; |
| EVERYONE | &quot;everyone&quot; |
| ASK | &quot;ask&quot; |
| GRANT | &quot;grant&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: RuleEffectEnum

| Name | Value |
|---- | -----|
| GRANT | &quot;grant&quot; |
| EVERYONE | &quot;everyone&quot; |
| ASK | &quot;ask&quot; |
| BLOCK | &quot;block&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



