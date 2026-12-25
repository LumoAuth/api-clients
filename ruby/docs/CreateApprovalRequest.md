# LumoAuthApiClient::CreateApprovalRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **task_id** | **String** | Agent task identifier (&lt;&#x3D;128 chars). | [optional] |
| **reason** | **String** | Human-readable action description (&lt;&#x3D;480 chars). | [optional] |
| **impact** | **String** | One of low, medium, high, critical. | [optional] |
| **on_behalf_of** | **String** | Leave it out (or send null) to ask the agent&#39;s own owner: that form is on every plan, needs no delegation switch, always waits in the owner&#39;s approvals inbox in the portal, and counts against the plan&#39;s monthly agent approvals. A user id or email asks that user instead and needs \&quot;May act on behalf of users\&quot; on the agent, also when it names the owner. A request for the owner also goes to the owner&#39;s LumoAuth app and to the organization&#39;s Slack and Discord approval channels that have agent approvals switched on. | [optional] |
| **expires_in** | **Integer** | Seconds the person has to answer (60-600, default 120). An integer outside the range is clamped. | [optional][default to 120] |
| **authorization_details** | [**CreateApprovalRequestAuthorizationDetails**](CreateApprovalRequestAuthorizationDetails.md) |  | [optional] |
| **meta** | [**CreateApprovalRequestMeta**](CreateApprovalRequestMeta.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CreateApprovalRequest.new(
  task_id: task_abc123,
  reason: null,
  impact: medium,
  on_behalf_of: null,
  expires_in: null,
  authorization_details: null,
  meta: null
)
```

