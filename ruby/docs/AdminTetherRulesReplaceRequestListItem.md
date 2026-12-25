# LumoAuthApiClient::AdminTetherRulesReplaceRequestListItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **String** |  | [optional] |
| **name** | **String** |  |  |
| **effect** | **String** | ask: the action waits until a person answers; without an answer in time it is blocked. |  |
| **enabled** | **Boolean** |  | [optional][default to true] |
| **severity** | **String** | How serious a match is, for alerts. | [optional][default to &#39;medium&#39;] |
| **mode** | **String** | Deny and Ask rules only. monitor: this rule records what it would have done. | [optional][default to &#39;enforce&#39;] |
| **monitor_until** | **Date** | Deny and Ask rules with mode monitor: the day (UTC) from which the rule enforces by itself. | [optional] |
| **approver** | **Hash&lt;String, Object&gt;** | Ask rules only: who answers. &#x60;{\&quot;type\&quot;:\&quot;admins\&quot;}&#x60; (default), &#x60;{\&quot;type\&quot;:\&quot;user\&quot;,\&quot;user_id\&quot;:\&quot;&lt;id of a user of this organization&gt;\&quot;}&#x60; or &#x60;{\&quot;type\&quot;:\&quot;self\&quot;}&#x60; (the developer confirms in the coding tool). | [optional] |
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
  severity: null,
  mode: null,
  monitor_until: null,
  approver: null,
  match: null,
  message: null
)
```

