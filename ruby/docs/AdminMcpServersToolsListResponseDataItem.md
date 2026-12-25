# LumoAuthApiClient::AdminMcpServersToolsListResponseDataItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **name** | **String** |  | [optional] |
| **state** | **String** |  | [optional] |
| **kind** | **String** | One of the six kinds of the LumoAuth Guard. It decides which rule of the per-tool grants applies. It is the administrator&#39;s choice, else the kind that was stored when the definition was approved, else (never approved) the kind that the name says. | [optional] |
| **suggested_kind** | **String** | The kind that the name and the definition of the tool suggest now. It differs from &#x60;kind&#x60; when an administrator chose another kind, and for a tool that was approved under earlier name rules. | [optional] |
| **grantable** | **Boolean** | False for a tool whose name is longer than 80 bytes of UTF-8, holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;, or holds a control character. Such a tool can never be granted, checked or approved. Rename it in the MCP server. | [optional] |
| **not_grantable_reason** | **String** |  | [optional] |
| **not_grantable_message** | **String** |  | [optional] |
| **effect** | **String** | What a call of the tool meets right now, from the function that decides a call. &#x60;not_grantable&#x60;: the name can never be granted. &#x60;withheld&#x60;: tool pinning withholds the tool until its definition is approved. &#x60;block&#x60;, &#x60;everyone&#x60;, &#x60;ask&#x60;, &#x60;grant&#x60;: the rule for the tool&#39;s kind; a tool without an approved definition needs a grant unless its kind is blocked. Read it together with &#x60;tool_policy_enabled&#x60;: while per-tool grants are off, the server does not ask about a tool that is neither &#x60;not_grantable&#x60; nor &#x60;withheld&#x60;. | [optional] |
| **rule_effect** | **String** | The rule for the tool&#39;s kind alone, without the name rule and tool pinning. | [optional] |
| **approved_hash** | **String** |  | [optional] |
| **waiting_hash** | **String** |  | [optional] |
| **present** | **Boolean** | Whether the last complete report listed the tool. | [optional] |
| **first_seen_at** | **Time** |  | [optional] |
| **last_seen_at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpServersToolsListResponseDataItem.new(
  name: null,
  state: null,
  kind: null,
  suggested_kind: null,
  grantable: null,
  not_grantable_reason: null,
  not_grantable_message: null,
  effect: null,
  rule_effect: null,
  approved_hash: null,
  waiting_hash: null,
  present: null,
  first_seen_at: null,
  last_seen_at: null
)
```

