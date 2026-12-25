

# AdminTetherRulesReplaceRequestListItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **String** |  |  [optional] |
|**name** | **String** |  |  |
|**effect** | [**EffectEnum**](#EffectEnum) | ask: the action waits until a person answers; without an answer in time it is blocked. |  |
|**enabled** | **Boolean** |  |  [optional] |
|**severity** | [**SeverityEnum**](#SeverityEnum) | How serious a match is, for alerts. |  [optional] |
|**mode** | [**ModeEnum**](#ModeEnum) | Deny and Ask rules only. monitor: this rule records what it would have done. |  [optional] |
|**monitorUntil** | **LocalDate** | Deny and Ask rules with mode monitor: the day (UTC) from which the rule enforces by itself. |  [optional] |
|**approver** | **Map&lt;String, Object&gt;** | Ask rules only: who answers. &#x60;{\&quot;type\&quot;:\&quot;admins\&quot;}&#x60; (default), &#x60;{\&quot;type\&quot;:\&quot;user\&quot;,\&quot;user_id\&quot;:\&quot;&lt;id of a user of this organization&gt;\&quot;}&#x60; or &#x60;{\&quot;type\&quot;:\&quot;self\&quot;}&#x60; (the developer confirms in the coding tool). |  [optional] |
|**match** | **Map&lt;String, List&lt;String&gt;&gt;** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. |  |
|**message** | **String** |  |  [optional] |



## Enum: EffectEnum

| Name | Value |
|---- | -----|
| ALLOW | &quot;allow&quot; |
| DENY | &quot;deny&quot; |
| ASK | &quot;ask&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: SeverityEnum

| Name | Value |
|---- | -----|
| LOW | &quot;low&quot; |
| MEDIUM | &quot;medium&quot; |
| HIGH | &quot;high&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: ModeEnum

| Name | Value |
|---- | -----|
| ENFORCE | &quot;enforce&quot; |
| MONITOR | &quot;monitor&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



