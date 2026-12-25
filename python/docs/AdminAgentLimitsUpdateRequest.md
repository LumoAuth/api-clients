# AdminAgentLimitsUpdateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** | The action that the rule limits, in the form &lt;resource&gt;:&lt;action&gt;, for example refunds:create. refunds:* covers every action of the resource. * covers every action and takes max_count only. The dot form (refunds.create) is refused. A tool of an MCP server is mcp:&lt;server id&gt;:&lt;tool&gt;, with the tool name as the server spells it (at most 80 bytes; no \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot;, \&quot;*\&quot; or control character); mcp:&lt;server id&gt;:* covers every tool of the server. | [optional] 
**agent_id** | **str** | The agent that the rule is for. Leave it out, or send null, for a rule that applies to every agent of the organization. | [optional] 
**scope** | **str** | What gets its own counter: agent (default), user (the user whom the agent acts for), task (one just-in-time task) or organization (every agent together). | [optional] 
**window** | **str** | The time over which the rule counts: minute, hour, day or month (aligned to the clock in UTC), or task (the whole life of one just-in-time task). | [optional] 
**max_count** | **int** | The most uses in one window: a whole number from 1 to 1,000,000. | [optional] 
**max_amount** | **str** | The most that the amounts of the uses may sum up to in one window, as a decimal string such as \&quot;500.00\&quot;. Needs currency. A call for an action with such a rule must state its amount. | [optional] 
**currency** | **str** | The ISO 4217 code of max_amount in upper case, for example USD. Amounts in another currency are not counted by this rule; they need a rule of their own. | [optional] 
**on_exceed** | **str** | deny (default): a use over the ceiling is refused. review: it is sent to a person, and counted when that person approves it. | [optional] 
**enabled** | **bool** | false switches the rule off without deleting it. Default true. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_limits_update_request import AdminAgentLimitsUpdateRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentLimitsUpdateRequest from a JSON string
admin_agent_limits_update_request_instance = AdminAgentLimitsUpdateRequest.from_json(json)
# print the JSON string representation of the object
print(AdminAgentLimitsUpdateRequest.to_json())

# convert the object into a dict
admin_agent_limits_update_request_dict = admin_agent_limits_update_request_instance.to_dict()
# create an instance of AdminAgentLimitsUpdateRequest from a dict
admin_agent_limits_update_request_from_dict = AdminAgentLimitsUpdateRequest.from_dict(admin_agent_limits_update_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


