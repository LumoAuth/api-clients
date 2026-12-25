# LumoAuthApiClient::OauthCliClientMetadataResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **client_id** | **String** | The address of this document. | [optional] |
| **client_name** | **String** |  | [optional] |
| **application_type** | **String** |  | [optional] |
| **redirect_uris** | **Array&lt;String&gt;** | Loopback addresses; the tool listens on a port that the system picks. | [optional] |
| **grant_types** | **Array&lt;String&gt;** |  | [optional] |
| **response_types** | **Array&lt;String&gt;** |  | [optional] |
| **token_endpoint_auth_method** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::OauthCliClientMetadataResponse.new(
  client_id: null,
  client_name: LumoAuth CLI,
  application_type: native,
  redirect_uris: [&quot;http://127.0.0.1/callback&quot;,&quot;http://localhost/callback&quot;],
  grant_types: [&quot;authorization_code&quot;],
  response_types: [&quot;code&quot;],
  token_endpoint_auth_method: none
)
```

