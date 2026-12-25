# LumoAuthApiClient::AdminAgentLimitsCreateResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **data** | **Object** | A limit rule: limit_id, agent_id, action, scope, window, max_count, max_amount, currency, on_exceed, enabled, description (the rule as a sentence), created_at, updated_at, and what it has counted in the window that is running now: used_count, used_amount, window_ends_at. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentLimitsCreateResponse.new(
  data: null
)
```

