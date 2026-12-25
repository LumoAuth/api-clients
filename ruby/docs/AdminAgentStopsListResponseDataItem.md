# LumoAuthApiClient::AdminAgentStopsListResponseDataItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **Integer** |  | [optional] |
| **agent_id** | **String** |  | [optional] |
| **agent_name** | **String** |  | [optional] |
| **stopped_at** | **Time** |  | [optional] |
| **status_after** | **String** |  | [optional] |
| **cause** | **String** |  | [optional] |
| **rule** | **String** |  | [optional] |
| **resumed_at** | **Time** |  | [optional] |
| **latest_token_expiry** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentStopsListResponseDataItem.new(
  id: null,
  agent_id: null,
  agent_name: null,
  stopped_at: null,
  status_after: null,
  cause: null,
  rule: null,
  resumed_at: null,
  latest_token_expiry: null
)
```

