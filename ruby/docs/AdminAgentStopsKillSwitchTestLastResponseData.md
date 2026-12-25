# LumoAuthApiClient::AdminAgentStopsKillSwitchTestLastResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **at** | **Time** |  | [optional] |
| **passed** | **Boolean** |  | [optional] |
| **stop_ms** | **Integer** | How long the stop took. | [optional] |
| **by** | **String** | The user who ran it. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentStopsKillSwitchTestLastResponseData.new(
  at: null,
  passed: null,
  stop_ms: null,
  by: null
)
```

