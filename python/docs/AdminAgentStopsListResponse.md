# AdminAgentStopsListResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**List[AdminAgentStopsListResponseDataItem]**](AdminAgentStopsListResponseDataItem.md) |  | [optional] 
**resource_type** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_list_response import AdminAgentStopsListResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsListResponse from a JSON string
admin_agent_stops_list_response_instance = AdminAgentStopsListResponse.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsListResponse.to_json())

# convert the object into a dict
admin_agent_stops_list_response_dict = admin_agent_stops_list_response_instance.to_dict()
# create an instance of AdminAgentStopsListResponse from a dict
admin_agent_stops_list_response_from_dict = AdminAgentStopsListResponse.from_dict(admin_agent_stops_list_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


