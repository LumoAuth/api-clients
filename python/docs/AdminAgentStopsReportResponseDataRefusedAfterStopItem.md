# AdminAgentStopsReportResponseDataRefusedAfterStopItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**time** | **datetime** |  | [optional] 
**event** | **str** |  | [optional] 
**mcp_server** | **str** |  | [optional] 
**server_name** | **str** |  | [optional] 
**reason** | **str** |  | [optional] 
**tool** | **str** |  | [optional] 
**count** | **int** |  | [optional] 
**names_agent** | **bool** |  | [optional] 
**audit_id** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_report_response_data_refused_after_stop_item import AdminAgentStopsReportResponseDataRefusedAfterStopItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsReportResponseDataRefusedAfterStopItem from a JSON string
admin_agent_stops_report_response_data_refused_after_stop_item_instance = AdminAgentStopsReportResponseDataRefusedAfterStopItem.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsReportResponseDataRefusedAfterStopItem.to_json())

# convert the object into a dict
admin_agent_stops_report_response_data_refused_after_stop_item_dict = admin_agent_stops_report_response_data_refused_after_stop_item_instance.to_dict()
# create an instance of AdminAgentStopsReportResponseDataRefusedAfterStopItem from a dict
admin_agent_stops_report_response_data_refused_after_stop_item_from_dict = AdminAgentStopsReportResponseDataRefusedAfterStopItem.from_dict(admin_agent_stops_report_response_data_refused_after_stop_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


