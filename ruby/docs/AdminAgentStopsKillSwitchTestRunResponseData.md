# LumoAuthApiClient::AdminAgentStopsKillSwitchTestRunResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **passed** | **Boolean** |  | [optional] |
| **at** | **Time** |  | [optional] |
| **stop_ms** | **Integer** |  | [optional] |
| **stop_id** | **Integer** | The stop of the test agent; its containment report is at /agent-stops/{stopId}. | [optional] |
| **steps** | [**Array&lt;AdminAgentStopsKillSwitchTestRunResponseDataStepsItem&gt;**](AdminAgentStopsKillSwitchTestRunResponseDataStepsItem.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentStopsKillSwitchTestRunResponseData.new(
  passed: null,
  at: null,
  stop_ms: null,
  stop_id: null,
  steps: null
)
```

