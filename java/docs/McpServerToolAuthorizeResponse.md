

# McpServerToolAuthorizeResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**allowed** | **Boolean** |  |  [optional] |
|**reason** | [**ReasonEnum**](#ReasonEnum) |  |  [optional] |
|**maxAge** | **Integer** | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. |  [optional] |
|**limit** | **Object** | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). |  [optional] |
|**retryAfter** | **Integer** | With reason limit_exceeded: seconds until the window of the rule ends. |  [optional] |
|**message** | **String** | With reason limit_exceeded: one sentence for the caller. |  [optional] |
|**needsApproval** | **Boolean** | With reason limit_exceeded: the rule sends a call above the ceiling to a person. |  [optional] |
|**tier** | [**TierEnum**](#TierEnum) | The kind of the tool: one of the six kinds of the LumoAuth Guard. |  [optional] |
|**effect** | [**EffectEnum**](#EffectEnum) |  |  [optional] |
|**subject** | **Object** |  |  [optional] |
|**resource** | **Object** |  |  [optional] |
|**decisions** | **Object** | List form only: tool name to {allowed, reason, tier, effect}. |  [optional] |



## Enum: ReasonEnum

| Name | Value |
|---- | -----|
| GRANTED | &quot;granted&quot; |
| EVERYONE | &quot;everyone&quot; |
| APPROVED | &quot;approved&quot; |
| NO_MATCHING_GRANT | &quot;no_matching_grant&quot; |
| BLOCKED_BY_POLICY | &quot;blocked_by_policy&quot; |
| APPROVAL_REQUIRED | &quot;approval_required&quot; |
| TOOL_NOT_APPROVED | &quot;tool_not_approved&quot; |
| TOOL_NOT_GRANTABLE | &quot;tool_not_grantable&quot; |
| LIMIT_EXCEEDED | &quot;limit_exceeded&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: TierEnum

| Name | Value |
|---- | -----|
| READ | &quot;read&quot; |
| WRITE | &quot;write&quot; |
| EXECUTE | &quot;execute&quot; |
| EXTERNAL | &quot;external&quot; |
| DESTRUCTIVE | &quot;destructive&quot; |
| ADMIN | &quot;admin&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: EffectEnum

| Name | Value |
|---- | -----|
| GRANT | &quot;grant&quot; |
| EVERYONE | &quot;everyone&quot; |
| ASK | &quot;ask&quot; |
| BLOCK | &quot;block&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



