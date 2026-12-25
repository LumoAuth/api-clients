# AdminAgentStopsListResponseDataItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  | [optional] 
**agent_id** | **str** |  | [optional] 
**agent_name** | **str** |  | [optional] 
**stopped_at** | **datetime** |  | [optional] 
**status_after** | **str** |  | [optional] 
**cause** | **str** |  | [optional] 
**rule** | **str** |  | [optional] 
**resumed_at** | **datetime** |  | [optional] 
**latest_token_expiry** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_list_response_data_item import AdminAgentStopsListResponseDataItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsListResponseDataItem from a JSON string
admin_agent_stops_list_response_data_item_instance = AdminAgentStopsListResponseDataItem.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsListResponseDataItem.to_json())

# convert the object into a dict
admin_agent_stops_list_response_data_item_dict = admin_agent_stops_list_response_data_item_instance.to_dict()
# create an instance of AdminAgentStopsListResponseDataItem from a dict
admin_agent_stops_list_response_data_item_from_dict = AdminAgentStopsListResponseDataItem.from_dict(admin_agent_stops_list_response_data_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


