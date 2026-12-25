

# AdminAgentLimitsUpdateRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**action** | **String** | The action that the rule limits, in the form &lt;resource&gt;:&lt;action&gt;, for example refunds:create. refunds:* covers every action of the resource. * covers every action and takes max_count only. The dot form (refunds.create) is refused. A tool of an MCP server is mcp:&lt;server id&gt;:&lt;tool&gt;, with the tool name as the server spells it (at most 80 bytes; no \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot;, \&quot;*\&quot; or control character); mcp:&lt;server id&gt;:* covers every tool of the server. |  [optional] |
|**agentId** | **String** | The agent that the rule is for. Leave it out, or send null, for a rule that applies to every agent of the organization. |  [optional] |
|**scope** | [**ScopeEnum**](#ScopeEnum) | What gets its own counter: agent (default), user (the user whom the agent acts for), task (one just-in-time task) or organization (every agent together). |  [optional] |
|**window** | [**WindowEnum**](#WindowEnum) | The time over which the rule counts: minute, hour, day or month (aligned to the clock in UTC), or task (the whole life of one just-in-time task). |  [optional] |
|**maxCount** | **Integer** | The most uses in one window: a whole number from 1 to 1,000,000. |  [optional] |
|**maxAmount** | **String** | The most that the amounts of the uses may sum up to in one window, as a decimal string such as \&quot;500.00\&quot;. Needs currency. A call for an action with such a rule must state its amount. |  [optional] |
|**currency** | **String** | The ISO 4217 code of max_amount in upper case, for example USD. Amounts in another currency are not counted by this rule; they need a rule of their own. |  [optional] |
|**onExceed** | [**OnExceedEnum**](#OnExceedEnum) | deny (default): a use over the ceiling is refused. review: it is sent to a person, and counted when that person approves it. |  [optional] |
|**enabled** | **Boolean** | false switches the rule off without deleting it. Default true. |  [optional] |



## Enum: ScopeEnum

| Name | Value |
|---- | -----|
| AGENT | &quot;agent&quot; |
| USER | &quot;user&quot; |
| TASK | &quot;task&quot; |
| ORGANIZATION | &quot;organization&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: WindowEnum

| Name | Value |
|---- | -----|
| TASK | &quot;task&quot; |
| MINUTE | &quot;minute&quot; |
| HOUR | &quot;hour&quot; |
| DAY | &quot;day&quot; |
| MONTH | &quot;month&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: OnExceedEnum

| Name | Value |
|---- | -----|
| DENY | &quot;deny&quot; |
| REVIEW | &quot;review&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



