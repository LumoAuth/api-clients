# AdminAgentStopsRulesResponseDataItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | [optional] 
**label** | **str** |  | [optional] 
**description** | **str** |  | [optional] 
**enabled** | **bool** |  | [optional] 
**threshold** | **int** |  | [optional] 
**response** | **str** |  | [optional] 
**window_seconds** | **int** |  | [optional] 
**default** | [**AdminAgentStopsRulesResponseDataItemDefault**](AdminAgentStopsRulesResponseDataItemDefault.md) |  | [optional] 
**bounds** | [**AdminAgentStopsRulesResponseDataItemBounds**](AdminAgentStopsRulesResponseDataItemBounds.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_rules_response_data_item import AdminAgentStopsRulesResponseDataItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsRulesResponseDataItem from a JSON string
admin_agent_stops_rules_response_data_item_instance = AdminAgentStopsRulesResponseDataItem.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsRulesResponseDataItem.to_json())

# convert the object into a dict
admin_agent_stops_rules_response_data_item_dict = admin_agent_stops_rules_response_data_item_instance.to_dict()
# create an instance of AdminAgentStopsRulesResponseDataItem from a dict
admin_agent_stops_rules_response_data_item_from_dict = AdminAgentStopsRulesResponseDataItem.from_dict(admin_agent_stops_rules_response_data_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


