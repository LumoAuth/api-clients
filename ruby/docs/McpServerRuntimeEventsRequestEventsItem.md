# LumoAuthApiClient::McpServerRuntimeEventsRequestEventsItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **type** | **String** |  |  |
| **reason** | **String** | &#x60;request_refused&#x60; only. | [optional] |
| **tool** | **String** |  | [optional] |
| **count** | **Integer** | &#x60;request_refused&#x60; only. | [optional] |
| **action_id** | **String** | &#x60;tool_outcome&#x60; only: the &#x60;Lumo-Action-Id&#x60; of the decision that allowed the call. | [optional] |
| **outcome** | **String** | &#x60;tool_outcome&#x60; only. | [optional] |
| **duration_ms** | **Integer** | &#x60;tool_outcome&#x60; only: how long the tool ran. | [optional] |
| **error_code** | **String** | &#x60;tool_outcome&#x60; only: a short code (1 to 64 letters, digits, \&quot;_\&quot;, \&quot;.\&quot;, \&quot;:\&quot; or \&quot;-\&quot;), never a message. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeEventsRequestEventsItem.new(
  type: null,
  reason: null,
  tool: null,
  count: null,
  action_id: null,
  outcome: null,
  duration_ms: null,
  error_code: null
)
```

