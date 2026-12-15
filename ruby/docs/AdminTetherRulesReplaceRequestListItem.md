# LumoAuthApiClient::AdminTetherRulesReplaceRequestListItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **String** |  | [optional] |
| **name** | **String** |  |  |
| **effect** | **String** |  |  |
| **enabled** | **Boolean** |  | [optional][default to true] |
| **match** | **Hash&lt;String, Array&lt;String&gt;&gt;** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. |  |
| **message** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminTetherRulesReplaceRequestListItem.new(
  id: tr_0123456789abcdef,
  name: null,
  effect: null,
  enabled: null,
  match: null,
  message: null
)
```

