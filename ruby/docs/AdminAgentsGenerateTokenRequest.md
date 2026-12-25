# LumoAuthApiClient::AdminAgentsGenerateTokenRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **expires_in** | **Integer** | Token lifetime in seconds. Default 3600, minimum 60, at most 86400 (24 hours). Above 3600 only together with &#x60;resource&#x60;: a long-lived token is always bound to one MCP server, never to the organization API. | [optional] |
| **scopes** | **Array&lt;String&gt;** | Optional subset of the agent&#39;s capabilities to carry in the token. Omit for all of them; a scope the agent does not have is rejected with 400. | [optional] |
| **resource** | **String** | Optional resource URI of an active MCP server of this organization. The token is then audience-bound to that server (and no longer works on the LumoAuth API) and lives at most the server&#39;s token lifetime. A server that requires DPoP needs &#x60;dpopJkt&#x60; too. | [optional] |
| **dpop_jkt** | **String** | Optional. The RFC 7638 SHA-256 thumbprint of the public JWK of the key that will present the token. The token then carries it as &#x60;cnf.jkt&#x60; (RFC 9449), &#x60;tokenType&#x60; is &#x60;DPoP&#x60;, and every request with the token needs a DPoP proof signed with that key. Required for an agent that only takes DPoP-bound tokens and for an MCP server that requires DPoP. The spelling &#x60;dpop_jkt&#x60; is accepted too. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentsGenerateTokenRequest.new(
  expires_in: 600,
  scopes: [&quot;invoices:read&quot;],
  resource: https://invoices.example.com/mcp,
  dpop_jkt: 0ZcOCORZNYy-DWpqq30jZyJGHTN0d2HglBV3uiguA4I
)
```

