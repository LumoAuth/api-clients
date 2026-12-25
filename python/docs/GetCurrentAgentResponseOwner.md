# GetCurrentAgentResponseOwner

Present when the principal is an agent: the user who is responsible for the agent, the one whom a request without on_behalf_of reaches. `null` when the agent has no owner in this organization. It holds the id only, never a name or an address.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **str** | The user id, as accepted in on_behalf_of. | [optional] 

## Example

```python
from lumoauth_api_client.models.get_current_agent_response_owner import GetCurrentAgentResponseOwner

# TODO update the JSON string below
json = "{}"
# create an instance of GetCurrentAgentResponseOwner from a JSON string
get_current_agent_response_owner_instance = GetCurrentAgentResponseOwner.from_json(json)
# print the JSON string representation of the object
print(GetCurrentAgentResponseOwner.to_json())

# convert the object into a dict
get_current_agent_response_owner_dict = get_current_agent_response_owner_instance.to_dict()
# create an instance of GetCurrentAgentResponseOwner from a dict
get_current_agent_response_owner_from_dict = GetCurrentAgentResponseOwner.from_dict(get_current_agent_response_owner_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


