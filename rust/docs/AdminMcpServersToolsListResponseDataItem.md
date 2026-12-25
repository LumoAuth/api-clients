# AdminMcpServersToolsListResponseDataItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**state** | Option<**String**> |  | [optional]
**kind** | Option<**String**> | One of the six kinds of the LumoAuth Guard. It decides which rule of the per-tool grants applies. It is the administrator's choice, else the kind that was stored when the definition was approved, else (never approved) the kind that the name says. | [optional]
**suggested_kind** | Option<**String**> | The kind that the name and the definition of the tool suggest now. It differs from `kind` when an administrator chose another kind, and for a tool that was approved under earlier name rules. | [optional]
**grantable** | Option<**bool**> | False for a tool whose name is longer than 80 bytes of UTF-8, holds \"/\", \":\", \"#\" or \"*\", or holds a control character. Such a tool can never be granted, checked or approved. Rename it in the MCP server. | [optional]
**not_grantable_reason** | Option<**String**> |  | [optional]
**not_grantable_message** | Option<**String**> |  | [optional]
**effect** | Option<**String**> | What a call of the tool meets right now, from the function that decides a call. `not_grantable`: the name can never be granted. `withheld`: tool pinning withholds the tool until its definition is approved. `block`, `everyone`, `ask`, `grant`: the rule for the tool's kind; a tool without an approved definition needs a grant unless its kind is blocked. Read it together with `tool_policy_enabled`: while per-tool grants are off, the server does not ask about a tool that is neither `not_grantable` nor `withheld`. | [optional]
**rule_effect** | Option<**String**> | The rule for the tool's kind alone, without the name rule and tool pinning. | [optional]
**approved_hash** | Option<**String**> |  | [optional]
**waiting_hash** | Option<**String**> |  | [optional]
**present** | Option<**bool**> | Whether the last complete report listed the tool. | [optional]
**first_seen_at** | Option<**String**> |  | [optional]
**last_seen_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


