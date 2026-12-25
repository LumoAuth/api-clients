# # AdminMcpServersToolsListResponseDataItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **string** |  | [optional]
**state** | **string** |  | [optional]
**kind** | **string** | One of the six kinds of the LumoAuth Guard. It decides which rule of the per-tool grants applies. It is the administrator&#39;s choice, else the kind that was stored when the definition was approved, else (never approved) the kind that the name says. | [optional]
**suggestedKind** | **string** | The kind that the name and the definition of the tool suggest now. It differs from &#x60;kind&#x60; when an administrator chose another kind, and for a tool that was approved under earlier name rules. | [optional]
**grantable** | **bool** | False for a tool whose name is longer than 80 bytes of UTF-8, holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;, or holds a control character. Such a tool can never be granted, checked or approved. Rename it in the MCP server. | [optional]
**notGrantableReason** | **string** |  | [optional]
**notGrantableMessage** | **string** |  | [optional]
**effect** | **string** | What a call of the tool meets right now, from the function that decides a call. &#x60;not_grantable&#x60;: the name can never be granted. &#x60;withheld&#x60;: tool pinning withholds the tool until its definition is approved. &#x60;block&#x60;, &#x60;everyone&#x60;, &#x60;ask&#x60;, &#x60;grant&#x60;: the rule for the tool&#39;s kind; a tool without an approved definition needs a grant unless its kind is blocked. Read it together with &#x60;tool_policy_enabled&#x60;: while per-tool grants are off, the server does not ask about a tool that is neither &#x60;not_grantable&#x60; nor &#x60;withheld&#x60;. | [optional]
**ruleEffect** | **string** | The rule for the tool&#39;s kind alone, without the name rule and tool pinning. | [optional]
**approvedHash** | **string** |  | [optional]
**waitingHash** | **string** |  | [optional]
**present** | **bool** | Whether the last complete report listed the tool. | [optional]
**firstSeenAt** | **\DateTime** |  | [optional]
**lastSeenAt** | **\DateTime** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
