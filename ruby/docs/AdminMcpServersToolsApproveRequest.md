# LumoAuthApiClient::AdminMcpServersToolsApproveRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **tools** | [**Array&lt;AdminMcpServersToolsApproveRequestToolsItem&gt;**](AdminMcpServersToolsApproveRequestToolsItem.md) |  | [optional] |
| **all** | **Boolean** | Approve every waiting definition. Needs &#x60;waiting_version&#x60;. Use &#x60;tools&#x60; or &#x60;all&#x60;, not both. | [optional] |
| **waiting_version** | **String** | With &#x60;all&#x60;: the &#x60;waiting_version&#x60; of the tool list that was reviewed. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpServersToolsApproveRequest.new(
  tools: null,
  all: null,
  waiting_version: sha256:…
)
```

