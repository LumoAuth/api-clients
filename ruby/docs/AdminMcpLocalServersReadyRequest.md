# LumoAuthApiClient::AdminMcpLocalServersReadyRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **resource_uri** | **String** | A loopback address: localhost, 127.0.0.1 or [::1]. |  |
| **name** | **String** | Name of a new server. Ignored when the address is registered already. | [optional] |
| **tool_policy_presets** | **Array&lt;String&gt;** | Rules of a new server. Without it, tools that only read are open to everyone who can sign in. Ignored when the address is registered already. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpLocalServersReadyRequest.new(
  resource_uri: http://localhost:8080/mcp,
  name: Invoices,
  tool_policy_presets: null
)
```

