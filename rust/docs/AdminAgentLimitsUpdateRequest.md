# AdminAgentLimitsUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | Option<**String**> | The action that the rule limits, in the form <resource>:<action>, for example refunds:create. refunds:* covers every action of the resource. * covers every action and takes max_count only. The dot form (refunds.create) is refused. A tool of an MCP server is mcp:<server id>:<tool>, with the tool name as the server spells it (at most 80 bytes; no \"/\", \":\", \"#\", \"*\" or control character); mcp:<server id>:* covers every tool of the server. | [optional]
**agent_id** | Option<**String**> | The agent that the rule is for. Leave it out, or send null, for a rule that applies to every agent of the organization. | [optional]
**scope** | Option<**String**> | What gets its own counter: agent (default), user (the user whom the agent acts for), task (one just-in-time task) or organization (every agent together). | [optional]
**window** | Option<**String**> | The time over which the rule counts: minute, hour, day or month (aligned to the clock in UTC), or task (the whole life of one just-in-time task). | [optional]
**max_count** | Option<**i32**> | The most uses in one window: a whole number from 1 to 1,000,000. | [optional]
**max_amount** | Option<**String**> | The most that the amounts of the uses may sum up to in one window, as a decimal string such as \"500.00\". Needs currency. A call for an action with such a rule must state its amount. | [optional]
**currency** | Option<**String**> | The ISO 4217 code of max_amount in upper case, for example USD. Amounts in another currency are not counted by this rule; they need a rule of their own. | [optional]
**on_exceed** | Option<**String**> | deny (default): a use over the ceiling is refused. review: it is sent to a person, and counted when that person approves it. | [optional]
**enabled** | Option<**bool**> | false switches the rule off without deleting it. Default true. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


