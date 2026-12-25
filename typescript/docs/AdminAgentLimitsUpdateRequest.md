# AdminAgentLimitsUpdateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **string** | The action that the rule limits, in the form &lt;resource&gt;:&lt;action&gt;, for example refunds:create. refunds:* covers every action of the resource. * covers every action and takes max_count only. The dot form (refunds.create) is refused. A tool of an MCP server is mcp:&lt;server id&gt;:&lt;tool&gt;, with the tool name as the server spells it (at most 80 bytes; no \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot;, \&quot;*\&quot; or control character); mcp:&lt;server id&gt;:* covers every tool of the server. | [optional] [default to undefined]
**agent_id** | **string** | The agent that the rule is for. Leave it out, or send null, for a rule that applies to every agent of the organization. | [optional] [default to undefined]
**scope** | **string** | What gets its own counter: agent (default), user (the user whom the agent acts for), task (one just-in-time task) or organization (every agent together). | [optional] [default to undefined]
**window** | **string** | The time over which the rule counts: minute, hour, day or month (aligned to the clock in UTC), or task (the whole life of one just-in-time task). | [optional] [default to undefined]
**max_count** | **number** | The most uses in one window: a whole number from 1 to 1,000,000. | [optional] [default to undefined]
**max_amount** | **string** | The most that the amounts of the uses may sum up to in one window, as a decimal string such as \&quot;500.00\&quot;. Needs currency. A call for an action with such a rule must state its amount. | [optional] [default to undefined]
**currency** | **string** | The ISO 4217 code of max_amount in upper case, for example USD. Amounts in another currency are not counted by this rule; they need a rule of their own. | [optional] [default to undefined]
**on_exceed** | **string** | deny (default): a use over the ceiling is refused. review: it is sent to a person, and counted when that person approves it. | [optional] [default to undefined]
**enabled** | **boolean** | false switches the rule off without deleting it. Default true. | [optional] [default to undefined]

## Example

```typescript
import { AdminAgentLimitsUpdateRequest } from '@lumoauth/api-client';

const instance: AdminAgentLimitsUpdateRequest = {
    action,
    agent_id,
    scope,
    window,
    max_count,
    max_amount,
    currency,
    on_exceed,
    enabled,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
