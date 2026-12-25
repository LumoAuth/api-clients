# LumoAuthApiClient::AdminMcpServersServerKeyCreateRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **public_key** | **String** | Optional. The base64url form of the 32 raw bytes of an Ed25519 public key that you created. LumoAuth then returns no private key. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpServersServerKeyCreateRequest.new(
  public_key: null
)
```

