# LumoAuthApiClient::McpServerRuntimeToolsResponseToolsItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **name** | **String** |  | [optional] |
| **hash** | **String** |  | [optional] |
| **approved_hash** | **String** |  | [optional] |
| **approved** | **Boolean** |  | [optional] |
| **grantable** | **Boolean** | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;. LumoAuth records such a tool and never approves or grants it. | [optional] |
| **not_grantable_reason** | **String** |  | [optional] |
| **message** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeToolsResponseToolsItem.new(
  name: null,
  hash: null,
  approved_hash: null,
  approved: null,
  grantable: null,
  not_grantable_reason: null,
  message: Cannot be granted: its name is longer than 80 bytes.
)
```

