# LumoAuthApiClient::AdminAgentStopsReportResponseDataEnforcementPointsItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **type** | **String** |  | [optional] |
| **name** | **String** |  | [optional] |
| **state** | **String** | enforced: LumoAuth itself. confirmed: the point asked LumoAuth after the stop. until_token_expiry: it held a live token and has not asked since. not_asked_since: no live token and no question since the stop. | [optional] |
| **last_checked_at** | **Time** |  | [optional] |
| **token_expires_at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentStopsReportResponseDataEnforcementPointsItem.new(
  type: null,
  name: null,
  state: null,
  last_checked_at: null,
  token_expires_at: null
)
```

