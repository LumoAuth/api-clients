

# AdminTetherRulesReplaceRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**version** | **Integer** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. |  [optional] |
|**fail** | [**FailEnum**](#FailEnum) | What a device does when it cannot read its rules. Not sent: no change. |  [optional] |
|**message** | **String** | What the coding agent is told when a rule blocks it. Not sent: no change. |  [optional] |
|**mode** | [**ModeEnum**](#ModeEnum) | monitor: every rule records what it would have done and blocks nothing. enforce: Deny and Ask rules apply, except the rules that are in monitor mode themselves. A new organization starts with monitor. Not sent: no change. |  [optional] |
|**monitorUntil** | **LocalDate** | With mode monitor: the day (UTC) from which the rules enforce by themselves. null: until mode is set to enforce. Not sent: no change, and null when mode is sent as enforce. |  [optional] |
|**askSeconds** | **Integer** | How long an Ask rule waits for a person before the action is blocked. Not sent: no change. |  [optional] |
|**_list** | [**List&lt;AdminTetherRulesReplaceRequestListItem&gt;**](AdminTetherRulesReplaceRequestListItem.md) |  |  |



## Enum: FailEnum

| Name | Value |
|---- | -----|
| OPEN | &quot;open&quot; |
| CLOSED | &quot;closed&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: ModeEnum

| Name | Value |
|---- | -----|
| ENFORCE | &quot;enforce&quot; |
| MONITOR | &quot;monitor&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



