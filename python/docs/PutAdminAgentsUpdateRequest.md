# PutAdminAgentsUpdateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | [optional] 
**description** | **str** |  | [optional] 
**capabilities** | **List[str]** |  | [optional] 
**budget_policy** | **Dict[str, object]** | The agent budget. Keys: max_api_calls_per_hour, max_api_calls_per_day, max_tokens_per_hour, max_tokens_per_day (whole numbers), max_cost_per_day_usd, max_cost_per_month_usd, hard_limit (USD), max_steps, timeout_seconds (whole numbers; stored and returned in UserInfo, never enforced by LumoAuth: the agent&#39;s own code must apply them), and the gateway-only max_cost_usd, monthly_usd, max_budget (USD). Each value must be greater than zero; an unknown key or an invalid value is refused with 400. An update replaces the whole policy; {} or null removes the budget, and a request without the field leaves it as it is. | [optional] 
**jwks** | **Dict[str, object]** | For private_key_jwt agents: replaces the public keys (inline JWK Set). Removing a key revokes the tokens that the agent holds. | [optional] 
**jwks_uri** | **str** | For private_key_jwt agents: https URL of the public key set. | [optional] 
**can_act_on_behalf_of_users** | **bool** | Whether the agent may act for users of the organization. Switching it on needs the delegation feature of the plan and an editor who holds every capability of the agent. | [optional] 
**owner_id** | **str** | Gives the agent a new owner: the id or the email address of an active account of the organization. The owner is the person in whose name the agent asks for just-in-time access and who receives its approval requests. The caller must hold every capability of the agent and every permission of the new owner (naming yourself always works). An agent whose owner was deleted, blocked or switched off (&#x60;needsNewOwner&#x60; in the agent object) needs a new owner before it can be activated. | [optional] 

## Example

```python
from lumoauth_api_client.models.put_admin_agents_update_request import PutAdminAgentsUpdateRequest

# TODO update the JSON string below
json = "{}"
# create an instance of PutAdminAgentsUpdateRequest from a JSON string
put_admin_agents_update_request_instance = PutAdminAgentsUpdateRequest.from_json(json)
# print the JSON string representation of the object
print(PutAdminAgentsUpdateRequest.to_json())

# convert the object into a dict
put_admin_agents_update_request_dict = put_admin_agents_update_request_instance.to_dict()
# create an instance of PutAdminAgentsUpdateRequest from a dict
put_admin_agents_update_request_from_dict = PutAdminAgentsUpdateRequest.from_dict(put_admin_agents_update_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


