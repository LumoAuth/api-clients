

# JitPendingRequestResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**requestId** | **String** |  |  [optional] |
|**agentId** | **String** |  |  [optional] |
|**agentName** | **String** |  |  [optional] |
|**agent** | **Object** |  |  [optional] |
|**taskId** | **String** |  |  [optional] |
|**authorizationDetails** | **Object** |  |  [optional] |
|**justification** | **String** |  |  [optional] |
|**riskLevel** | **String** |  |  [optional] |
|**onBehalfOf** | **String** |  |  [optional] |
|**delegationConsentRequired** | **Boolean** |  |  [optional] |
|**yourConsentRequired** | **Boolean** |  |  [optional] |
|**canDecide** | **Boolean** | Whether an approve or deny by the caller would be accepted now. |  [optional] |
|**reason** | [**ReasonEnum**](#ReasonEnum) | Why the caller cannot decide the request; null when &#x60;can_decide&#x60; is true. |  [optional] |
|**reasonDescription** | **String** |  |  [optional] |
|**requestedTtl** | **Integer** |  |  [optional] |
|**createdAt** | **OffsetDateTime** |  |  [optional] |
|**expiresAt** | **OffsetDateTime** |  |  [optional] |



## Enum: ReasonEnum

| Name | Value |
|---- | -----|
| AGENT_OWNER | &quot;agent_owner&quot; |
| ON_OWN_BEHALF | &quot;on_own_behalf&quot; |
| OUTSIDE_AGENT_AUDIENCE | &quot;outside_agent_audience&quot; |
| ACCOUNT_INACTIVE | &quot;account_inactive&quot; |
| MISSING_PERMISSION | &quot;missing_permission&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



