# LumoAuthApiClient::AdminAgentStopsListResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **data** | [**Array&lt;AdminAgentStopsListResponseDataItem&gt;**](AdminAgentStopsListResponseDataItem.md) |  | [optional] |
| **resource_type** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentStopsListResponse.new(
  data: null,
  resource_type: agent_stops
)
```

