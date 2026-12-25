# LumoAuthApiClient::CreateApprovalResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **approval_token** | **String** |  | [optional] |
| **status** | **String** |  | [optional] |
| **expires_at** | **Time** |  | [optional] |
| **task_id** | **String** |  | [optional] |
| **impact** | **String** |  | [optional] |
| **delivery** | **Array&lt;String&gt;** | Where the request went: &#x60;push&#x60; (the LumoAuth app), &#x60;slack&#x60;, &#x60;discord&#x60;, &#x60;inbox&#x60; (the owner&#39;s approvals inbox in the portal; only for a request without on_behalf_of). | [optional] |
| **approval_url** | **String** | Only for a request without on_behalf_of: the page where the owner answers after signing in. The address carries no credential; show it to the person who runs the agent. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CreateApprovalResponse.new(
  approval_token: null,
  status: pending,
  expires_at: null,
  task_id: null,
  impact: null,
  delivery: null,
  approval_url: null
)
```

