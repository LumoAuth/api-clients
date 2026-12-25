# LumoAuthApiClient::McpServerToolAuthorizeRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **subject** | [**McpServerToolAuthorizeRequestSubject**](McpServerToolAuthorizeRequestSubject.md) |  |  |
| **tool** | **String** |  | [optional] |
| **tools** | **Array&lt;String&gt;** | Several tools at once, for filtering a tool list. Use &#x60;tool&#x60; or &#x60;tools&#x60;, not both. | [optional] |
| **approval** | **String** | The MCP server found a person&#39;s approval for this call in the caller&#39;s token (for a tool whose rule is &#x60;ask&#x60;). | [optional] |
| **on_behalf_of** | **String** | Single form, agent subject: the user whom the agent acts for (the &#x60;sub&#x60; of a delegated token). Limit rules with the scope &#x60;user&#x60; count per this user. | [optional] |
| **actor** | [**McpServerToolAuthorizeRequestActor**](McpServerToolAuthorizeRequestActor.md) |  | [optional] |
| **amount** | **String** | Single form: the amount of the call, for limit rules that sum amounts. With &#x60;currency&#x60;. | [optional] |
| **currency** | **String** |  | [optional] |
| **task_id** | **String** | Single form: the task of the call, for limit rules per task. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerToolAuthorizeRequest.new(
  subject: null,
  tool: send_payment_reminder,
  tools: null,
  approval: null,
  on_behalf_of: null,
  actor: null,
  amount: 50.00,
  currency: USD,
  task_id: null
)
```

