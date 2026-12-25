# AdminAgentLimitsListResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **List[object]** |  | [optional] 
**total** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_limits_list_response import AdminAgentLimitsListResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentLimitsListResponse from a JSON string
admin_agent_limits_list_response_instance = AdminAgentLimitsListResponse.from_json(json)
# print the JSON string representation of the object
print(AdminAgentLimitsListResponse.to_json())

# convert the object into a dict
admin_agent_limits_list_response_dict = admin_agent_limits_list_response_instance.to_dict()
# create an instance of AdminAgentLimitsListResponse from a dict
admin_agent_limits_list_response_from_dict = AdminAgentLimitsListResponse.from_dict(admin_agent_limits_list_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


