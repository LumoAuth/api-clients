

# AdminMcpServersToolsListResponseKindsItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**kind** | [**KindEnum**](#KindEnum) |  |  [optional] |
|**label** | **String** |  |  [optional] |
|**meaning** | **String** |  |  [optional] |
|**effects** | [**List&lt;EffectsEnum&gt;**](#List&lt;EffectsEnum&gt;) | The rule values that the kind may have. |  [optional] |
|**followsWrite** | **Boolean** | True for execute, external and admin: the kind uses the rule for write while it has no rule of its own. |  [optional] |
|**rule** | [**RuleEnum**](#RuleEnum) | The rule of the kind on this server now. |  [optional] |



## Enum: KindEnum

| Name | Value |
|---- | -----|
| READ | &quot;read&quot; |
| WRITE | &quot;write&quot; |
| EXECUTE | &quot;execute&quot; |
| EXTERNAL | &quot;external&quot; |
| DESTRUCTIVE | &quot;destructive&quot; |
| ADMIN | &quot;admin&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: List&lt;EffectsEnum&gt;

| Name | Value |
|---- | -----|
| GRANT | &quot;grant&quot; |
| EVERYONE | &quot;everyone&quot; |
| ASK | &quot;ask&quot; |
| BLOCK | &quot;block&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: RuleEnum

| Name | Value |
|---- | -----|
| GRANT | &quot;grant&quot; |
| EVERYONE | &quot;everyone&quot; |
| ASK | &quot;ask&quot; |
| BLOCK | &quot;block&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



