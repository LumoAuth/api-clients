

# AdminAgentStopsRulesResponseDataItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**name** | [**NameEnum**](#NameEnum) |  |  [optional] |
|**label** | **String** |  |  [optional] |
|**description** | **String** |  |  [optional] |
|**enabled** | **Boolean** |  |  [optional] |
|**threshold** | **Integer** |  |  [optional] |
|**response** | [**ResponseEnum**](#ResponseEnum) |  |  [optional] |
|**windowSeconds** | **Integer** |  |  [optional] |
|**_default** | [**AdminAgentStopsRulesResponseDataItemDefault**](AdminAgentStopsRulesResponseDataItemDefault.md) |  |  [optional] |
|**bounds** | [**AdminAgentStopsRulesResponseDataItemBounds**](AdminAgentStopsRulesResponseDataItemBounds.md) |  |  [optional] |



## Enum: NameEnum

| Name | Value |
|---- | -----|
| TOKEN_RATE | &quot;token_rate&quot; |
| DENIALS_IN_A_ROW | &quot;denials_in_a_row&quot; |
| PRIVILEGED_FANOUT | &quot;privileged_fanout&quot; |
| CALLS_AFTER_BUDGET | &quot;calls_after_budget&quot; |
| APPROVAL_BURST | &quot;approval_burst&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: ResponseEnum

| Name | Value |
|---- | -----|
| ALERT | &quot;alert&quot; |
| SUSPEND | &quot;suspend&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



