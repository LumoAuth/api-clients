# AdminAgentsCreateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> | Required. Human-readable agent name. | [optional]
**description** | Option<**String**> |  | [optional]
**capabilities** | Option<**Vec<String>**> |  | [optional]
**budget_policy** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | The agent budget. Keys: max_api_calls_per_hour, max_api_calls_per_day, max_tokens_per_hour, max_tokens_per_day (whole numbers), max_cost_per_day_usd, max_cost_per_month_usd, hard_limit (USD), max_steps, timeout_seconds (whole numbers; stored and returned in UserInfo, never enforced by LumoAuth: the agent's own code must apply them), and the gateway-only max_cost_usd, monthly_usd, max_budget (USD). Each value must be greater than zero; an unknown key or an invalid value is refused with 400. Leave it out for an agent without a budget. | [optional]
**identity_type** | Option<**String**> | How the agent authenticates. Default api_key. | [optional]
**jwks** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | For private_key_jwt: the public keys of the agent, inline (a JWK Set). Private key members are refused. Send jwks or jwksUri, not both. | [optional]
**jwks_uri** | Option<**String**> | For private_key_jwt: https URL of the public key set of the agent. | [optional]
**can_act_on_behalf_of_users** | Option<**bool**> | Whether the agent may act for users of the organization: approval prompts on their phones, Token Vault connections, the on-behalf-of token exchange and JIT requests for a user. Needs the delegation feature of the plan. Default false. | [optional]
**owner_id** | Option<**String**> | The owner of the agent: the id or the email address of an active account of the organization. The caller must hold every permission of that account (naming yourself always works). Left out, the owner is the account that creates the agent; with an API key, the account that created the key. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


