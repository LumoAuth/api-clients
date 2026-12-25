# LumoAuthApiClient::AskRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **action** | **String** | The action to authorize. | [optional] |
| **context** | **Object** | Optional resource/attribute context for the decision. | [optional] |
| **amount** | **String** | What the call is worth, as a decimal string. Required for an action that has an amount limit. Used by limit rules only. | [optional] |
| **currency** | **String** | ISO 4217 code of amount. | [optional] |
| **on_behalf_of** | **String** | The user whom the agent acts for (id or email). Used by limit rules with the scope user. | [optional] |
| **audit** | **String** | Which decisions go to the audit log. denials (default): refusals only. always: allowed decisions too (agent.capability_check_allowed), for a tool-call hook that wants every decision on record. | [optional][default to &#39;denials&#39;] |
| **task_id** | **String** | Agent callers: the task that this question belongs to. Limit rules per task count by it, and it is kept on the action record, so the records of one task can be read together. A value of another form is refused with 400 invalid_request and field task_id. | [optional] |
| **arguments_digest** | **String** | Agent callers: SHA-256 of the arguments of the call that the question is about. Only the digest is kept, on the action record. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AskRequest.new(
  action: document:read,
  context: {&quot;id&quot;:&quot;123&quot;},
  amount: 50.00,
  currency: USD,
  on_behalf_of: null,
  audit: null,
  task_id: null,
  arguments_digest: null
)
```

