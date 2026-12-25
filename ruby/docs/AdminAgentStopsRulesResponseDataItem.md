# LumoAuthApiClient::AdminAgentStopsRulesResponseDataItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **name** | **String** |  | [optional] |
| **label** | **String** |  | [optional] |
| **description** | **String** |  | [optional] |
| **enabled** | **Boolean** |  | [optional] |
| **threshold** | **Integer** |  | [optional] |
| **response** | **String** |  | [optional] |
| **window_seconds** | **Integer** |  | [optional] |
| **default** | [**AdminAgentStopsRulesResponseDataItemDefault**](AdminAgentStopsRulesResponseDataItemDefault.md) |  | [optional] |
| **bounds** | [**AdminAgentStopsRulesResponseDataItemBounds**](AdminAgentStopsRulesResponseDataItemBounds.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentStopsRulesResponseDataItem.new(
  name: null,
  label: null,
  description: null,
  enabled: null,
  threshold: null,
  response: null,
  window_seconds: null,
  default: null,
  bounds: null
)
```

