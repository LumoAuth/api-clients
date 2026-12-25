# AdminAgentsCreateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** | Required. Human-readable agent name. | [optional] 
**description** | **str** |  | [optional] 
**capabilities** | **List[str]** |  | [optional] 
**budget_policy** | **Dict[str, object]** | The agent budget. Keys: max_api_calls_per_hour, max_api_calls_per_day, max_tokens_per_hour, max_tokens_per_day (whole numbers), max_cost_per_day_usd, max_cost_per_month_usd, hard_limit (USD), max_steps, timeout_seconds (whole numbers; stored and returned in UserInfo, never enforced by LumoAuth: the agent&#39;s own code must apply them), and the gateway-only max_cost_usd, monthly_usd, max_budget (USD). Each value must be greater than zero; an unknown key or an invalid value is refused with 400. Leave it out for an agent without a budget. | [optional] 
**identity_type** | **str** | How the agent authenticates. Default api_key. | [optional] 
**jwks** | **Dict[str, object]** | For private_key_jwt: the public keys of the agent, inline (a JWK Set). Private key members are refused. Send jwks or jwksUri, not both. | [optional] 
**jwks_uri** | **str** | For private_key_jwt: https URL of the public key set of the agent. | [optional] 
**can_act_on_behalf_of_users** | **bool** | Whether the agent may act for users of the organization: approval prompts on their phones, Token Vault connections, the on-behalf-of token exchange and JIT requests for a user. Needs the delegation feature of the plan. Default false. | [optional] 
**owner_id** | **str** | The owner of the agent: the id or the email address of an active account of the organization. The caller must hold every permission of that account (naming yourself always works). Left out, the owner is the account that creates the agent; with an API key, the account that created the key. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agents_create_request import AdminAgentsCreateRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentsCreateRequest from a JSON string
admin_agents_create_request_instance = AdminAgentsCreateRequest.from_json(json)
# print the JSON string representation of the object
print(AdminAgentsCreateRequest.to_json())

# convert the object into a dict
admin_agents_create_request_dict = admin_agents_create_request_instance.to_dict()
# create an instance of AdminAgentsCreateRequest from a dict
admin_agents_create_request_from_dict = AdminAgentsCreateRequest.from_dict(admin_agents_create_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


