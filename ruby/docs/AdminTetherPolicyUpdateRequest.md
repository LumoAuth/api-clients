# LumoAuthApiClient::AdminTetherPolicyUpdateRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **version** | **Integer** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] |
| **categories** | **Hash&lt;String, String&gt;** | Category &#x3D;&gt; level. Categories: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other. | [optional] |
| **limits** | [**AdminTetherPolicyUpdateRequestLimits**](AdminTetherPolicyUpdateRequestLimits.md) |  | [optional] |
| **redaction** | [**AdminTetherPolicyUpdateRequestRedaction**](AdminTetherPolicyUpdateRequestRedaction.md) |  | [optional] |
| **paths** | [**AdminTetherPolicyUpdateRequestPaths**](AdminTetherPolicyUpdateRequestPaths.md) |  | [optional] |
| **tools** | **Hash&lt;String, Boolean&gt;** | Coding tool &#x3D;&gt; recorded or not. | [optional] |
| **notice** | [**AdminTetherPolicyUpdateRequestNotice**](AdminTetherPolicyUpdateRequestNotice.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminTetherPolicyUpdateRequest.new(
  version: null,
  categories: null,
  limits: null,
  redaction: null,
  paths: null,
  tools: null,
  notice: null
)
```

