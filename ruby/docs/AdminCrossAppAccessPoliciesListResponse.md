# LumoAuthApiClient::AdminCrossAppAccessPoliciesListResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **data** | [**Array&lt;CrossAppAccessPolicy&gt;**](CrossAppAccessPolicy.md) |  | [optional] |
| **meta** | [**ListAuthorizationDetailsTypesResponseMeta**](ListAuthorizationDetailsTypesResponseMeta.md) |  | [optional] |
| **pagination** | [**PaginationMeta**](PaginationMeta.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminCrossAppAccessPoliciesListResponse.new(
  data: null,
  meta: null,
  pagination: null
)
```

