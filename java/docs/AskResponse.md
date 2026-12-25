

# AskResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**allowed** | **Boolean** |  |  [optional] |
|**action** | **String** |  |  [optional] |
|**context** | **Object** |  |  [optional] |
|**reason** | **String** |  |  [optional] |
|**decidedBy** | [**DecidedByEnum**](#DecidedByEnum) | Which check produced the answer. Always pdp for a user caller. limit: a limit rule of the organization refused a use that the capability check allowed. |  [optional] |
|**limit** | **Object** | Only with decided_by limit: the rule (limit_id, rule, reason, action, scope, window, on_exceed, max_count, used_count, max_amount, used_amount, currency, window_ends_at). |  [optional] |
|**retryAfter** | **Integer** | Only with decided_by limit: seconds until the window ends (also in the Retry-After header); null for a limit per task. |  [optional] |
|**needsApproval** | **Boolean** | Only with decided_by limit: the rule sends a use above the ceiling to a person. Ask for an approval. |  [optional] |
|**auditId** | **String** |  |  [optional] |
|**actionId** | **String** | Agent callers: the id of the signed action record of this decision. Also sent as the Lumo-Action-Id response header. Send it back as action_id in the tool-call report. |  [optional] |



## Enum: DecidedByEnum

| Name | Value |
|---- | -----|
| CAPABILITY | &quot;capability&quot; |
| PDP | &quot;pdp&quot; |
| DENY_OVERRIDE | &quot;deny_override&quot; |
| LIMIT | &quot;limit&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



