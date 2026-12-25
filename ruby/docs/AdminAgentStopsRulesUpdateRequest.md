# LumoAuthApiClient::AdminAgentStopsRulesUpdateRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **rules** | [**Hash&lt;String, AdminAgentStopsRulesUpdateRequestRulesValue&gt;**](AdminAgentStopsRulesUpdateRequestRulesValue.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentStopsRulesUpdateRequest.new(
  rules: {&quot;denials_in_a_row&quot;:{&quot;threshold&quot;:15,&quot;response&quot;:&quot;suspend&quot;}}
)
```

