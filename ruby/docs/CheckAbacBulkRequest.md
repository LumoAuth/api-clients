# LumoAuthApiClient::CheckAbacBulkRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **checks** | **Array&lt;Hash&lt;String, Object&gt;&gt;** | Each {\&quot;resourceType\&quot;, \&quot;action\&quot;, \&quot;resourceId\&quot;}. |  |
| **user_id** | **String** | Ask about this user instead of the caller, for every check. Needs the &#x60;authz:check&#x60; scope (or the &#x60;authz.check&#x60; permission). Required with an API key. | [optional] |
| **environment** | **Hash&lt;String, Object&gt;** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CheckAbacBulkRequest.new(
  checks: null,
  user_id: null,
  environment: null
)
```

