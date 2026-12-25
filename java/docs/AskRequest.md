

# AskRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**action** | **String** | The action to authorize. |  [optional] |
|**context** | **Object** | Optional resource/attribute context for the decision. |  [optional] |
|**amount** | **String** | What the call is worth, as a decimal string. Required for an action that has an amount limit. Used by limit rules only. |  [optional] |
|**currency** | **String** | ISO 4217 code of amount. |  [optional] |
|**onBehalfOf** | **String** | The user whom the agent acts for (id or email). Used by limit rules with the scope user. |  [optional] |
|**audit** | [**AuditEnum**](#AuditEnum) | Which decisions go to the audit log. denials (default): refusals only. always: allowed decisions too (agent.capability_check_allowed), for a tool-call hook that wants every decision on record. |  [optional] |
|**taskId** | **String** | Agent callers: the task that this question belongs to. Limit rules per task count by it, and it is kept on the action record, so the records of one task can be read together. A value of another form is refused with 400 invalid_request and field task_id. |  [optional] |
|**argumentsDigest** | **String** | Agent callers: SHA-256 of the arguments of the call that the question is about. Only the digest is kept, on the action record. |  [optional] |



## Enum: AuditEnum

| Name | Value |
|---- | -----|
| DENIALS | &quot;denials&quot; |
| ALWAYS | &quot;always&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



