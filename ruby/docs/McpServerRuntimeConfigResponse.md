# LumoAuthApiClient::McpServerRuntimeConfigResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **server_id** | **String** |  | [optional] |
| **status** | **String** |  | [optional] |
| **resource** | **String** |  | [optional] |
| **require_dpop** | **Boolean** |  | [optional] |
| **scopes_supported** | **Array&lt;String&gt;** |  | [optional] |
| **token_lifetime** | **Integer** |  | [optional] |
| **checks** | [**McpServerRuntimeConfigResponseChecks**](McpServerRuntimeConfigResponseChecks.md) |  | [optional] |
| **tool_policy** | [**McpServerRuntimeConfigResponseToolPolicy**](McpServerRuntimeConfigResponseToolPolicy.md) |  | [optional] |
| **tool_pinning** | [**McpServerRuntimeConfigResponseToolPinning**](McpServerRuntimeConfigResponseToolPinning.md) |  | [optional] |
| **tools** | **Array&lt;Object&gt;** |  | [optional] |
| **review_url** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeConfigResponse.new(
  server_id: null,
  status: null,
  resource: null,
  require_dpop: null,
  scopes_supported: null,
  token_lifetime: null,
  checks: null,
  tool_policy: null,
  tool_pinning: null,
  tools: null,
  review_url: null
)
```

