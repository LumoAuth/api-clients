

# AgentsMeToolCallsRequestCallsItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**tool** | **String** |  |  |
|**serverId** | **String** | The MCP server the tool belongs to, when it has one. |  [optional] |
|**decision** | [**DecisionEnum**](#DecisionEnum) |  |  |
|**outcome** | [**OutcomeEnum**](#OutcomeEnum) | not_run for a call that was denied, refused, expired or blocked (the default for those). |  [optional] |
|**durationMs** | **Integer** |  |  [optional] |
|**argumentsSha256** | **String** | SHA-256 of the arguments as the host serialized them. The arguments themselves are never sent. |  [optional] |
|**auditId** | **String** | audit_id of the Ask API answer that allowed or denied the call. |  [optional] |
|**occurredAt** | **OffsetDateTime** | When the call ran; within the last 24 hours. |  [optional] |
|**errorCode** | **String** | A short code for a failed call, never a message. |  [optional] |
|**actionId** | **String** | The action_id of the LumoAuth decision that this call followed (Ask API answer, or the Lumo-Action-Id response header). Joins the report to that decision in the action record. It must be a decision recorded for this agent. |  [optional] |
|**taskId** | **String** | The task that the call belongs to. |  [optional] |
|**traceparent** | **String** | W3C trace context of this call, for a report that is sent later or in a batch. Without it the traceparent header of the report request is used. |  [optional] |



## Enum: DecisionEnum

| Name | Value |
|---- | -----|
| ALLOWED | &quot;allowed&quot; |
| APPROVED | &quot;approved&quot; |
| DENIED | &quot;denied&quot; |
| REFUSED | &quot;refused&quot; |
| EXPIRED | &quot;expired&quot; |
| BLOCKED | &quot;blocked&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: OutcomeEnum

| Name | Value |
|---- | -----|
| SUCCEEDED | &quot;succeeded&quot; |
| FAILED | &quot;failed&quot; |
| NOT_RUN | &quot;not_run&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



