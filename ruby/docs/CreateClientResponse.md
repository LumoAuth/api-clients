# LumoAuthApiClient::CreateClientResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **data** | [**CreateClientResponseData**](CreateClientResponseData.md) |  | [optional] |
| **message** | **String** |  | [optional] |
| **ignored_fields** | **Array&lt;String&gt;** | Names of the request fields that had no effect: unknown ones, and read-only ones sent with another value (isPublic: send isConfidential). Absent when there are none. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CreateClientResponse.new(
  data: null,
  message: null,
  ignored_fields: null
)
```

