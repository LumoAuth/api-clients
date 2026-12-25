# LumoAuthApiClient::AdminMcpServersServerKeyCreateResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **server_id** | **String** |  | [optional] |
| **kid** | **String** | Key id: the first 16 hexadecimal characters of SHA-256 over the public key. | [optional] |
| **server_key** | **String** | lmsk_…: the private key, shown once. null when you registered your own public key. | [optional] |
| **keys** | **Array&lt;Object&gt;** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpServersServerKeyCreateResponseData.new(
  server_id: null,
  kid: null,
  server_key: null,
  keys: null
)
```

