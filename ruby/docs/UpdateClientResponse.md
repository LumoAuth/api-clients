# LumoAuthApiClient::UpdateClientResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **data** | [**OAuthClient**](OAuthClient.md) |  | [optional] |
| **message** | **String** |  | [optional] |
| **ignored_fields** | **Array&lt;String&gt;** | Names of the request fields that had no effect: unknown ones, and read-only ones sent with another value (isPublic: send isConfidential). Absent when there are none. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::UpdateClientResponse.new(
  data: null,
  message: null,
  ignored_fields: null
)
```

