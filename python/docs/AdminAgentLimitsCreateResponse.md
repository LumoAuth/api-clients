# AdminAgentLimitsCreateResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **object** | A limit rule: limit_id, agent_id, action, scope, window, max_count, max_amount, currency, on_exceed, enabled, description (the rule as a sentence), created_at, updated_at, and what it has counted in the window that is running now: used_count, used_amount, window_ends_at. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_limits_create_response import AdminAgentLimitsCreateResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentLimitsCreateResponse from a JSON string
admin_agent_limits_create_response_instance = AdminAgentLimitsCreateResponse.from_json(json)
# print the JSON string representation of the object
print(AdminAgentLimitsCreateResponse.to_json())

# convert the object into a dict
admin_agent_limits_create_response_dict = admin_agent_limits_create_response_instance.to_dict()
# create an instance of AdminAgentLimitsCreateResponse from a dict
admin_agent_limits_create_response_from_dict = AdminAgentLimitsCreateResponse.from_dict(admin_agent_limits_create_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


