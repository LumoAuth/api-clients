# LumoAuthApiClient::AdminCrossAppAccessIssuersListResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **data** | [**Array&lt;CrossAppAccessIssuer&gt;**](CrossAppAccessIssuer.md) |  | [optional] |
| **meta** | [**ListAuthorizationDetailsTypesResponseMeta**](ListAuthorizationDetailsTypesResponseMeta.md) |  | [optional] |
| **pagination** | [**PaginationMeta**](PaginationMeta.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminCrossAppAccessIssuersListResponse.new(
  data: null,
  meta: null,
  pagination: null
)
```

