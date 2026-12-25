

# McpServerRuntimeEventsRequestEventsItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**type** | [**TypeEnum**](#TypeEnum) |  |  |
|**reason** | [**ReasonEnum**](#ReasonEnum) | &#x60;request_refused&#x60; only. |  [optional] |
|**tool** | **String** |  |  [optional] |
|**count** | **Integer** | &#x60;request_refused&#x60; only. |  [optional] |
|**actionId** | **String** | &#x60;tool_outcome&#x60; only: the &#x60;Lumo-Action-Id&#x60; of the decision that allowed the call. |  [optional] |
|**outcome** | [**OutcomeEnum**](#OutcomeEnum) | &#x60;tool_outcome&#x60; only. |  [optional] |
|**durationMs** | **Integer** | &#x60;tool_outcome&#x60; only: how long the tool ran. |  [optional] |
|**errorCode** | **String** | &#x60;tool_outcome&#x60; only: a short code (1 to 64 letters, digits, \&quot;_\&quot;, \&quot;.\&quot;, \&quot;:\&quot; or \&quot;-\&quot;), never a message. |  [optional] |



## Enum: TypeEnum

| Name | Value |
|---- | -----|
| REQUEST_REFUSED | &quot;request_refused&quot; |
| TOOL_OUTCOME | &quot;tool_outcome&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: ReasonEnum

| Name | Value |
|---- | -----|
| MISSING_TOKEN | &quot;missing_token&quot; |
| INVALID_TOKEN | &quot;invalid_token&quot; |
| TOKEN_INACTIVE | &quot;token_inactive&quot; |
| INSUFFICIENT_SCOPE | &quot;insufficient_scope&quot; |
| TOOL_NOT_APPROVED | &quot;tool_not_approved&quot; |
| TOOL_NOT_GRANTED | &quot;tool_not_granted&quot; |
| TOOL_BLOCKED | &quot;tool_blocked&quot; |
| APPROVAL_REQUIRED | &quot;approval_required&quot; |
| LUMOAUTH_UNREACHABLE | &quot;lumoauth_unreachable&quot; |
| LIMIT_EXCEEDED | &quot;limit_exceeded&quot; |
| APPROVAL_NOT_REDEEMED | &quot;approval_not_redeemed&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: OutcomeEnum

| Name | Value |
|---- | -----|
| SUCCEEDED | &quot;succeeded&quot; |
| FAILED | &quot;failed&quot; |
| NOT_RUN | &quot;not_run&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



