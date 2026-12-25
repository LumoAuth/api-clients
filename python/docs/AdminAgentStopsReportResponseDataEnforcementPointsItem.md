# AdminAgentStopsReportResponseDataEnforcementPointsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**state** | **str** | enforced: LumoAuth itself. confirmed: the point asked LumoAuth after the stop. until_token_expiry: it held a live token and has not asked since. not_asked_since: no live token and no question since the stop. | [optional] 
**last_checked_at** | **datetime** |  | [optional] 
**token_expires_at** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_report_response_data_enforcement_points_item import AdminAgentStopsReportResponseDataEnforcementPointsItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsReportResponseDataEnforcementPointsItem from a JSON string
admin_agent_stops_report_response_data_enforcement_points_item_instance = AdminAgentStopsReportResponseDataEnforcementPointsItem.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsReportResponseDataEnforcementPointsItem.to_json())

# convert the object into a dict
admin_agent_stops_report_response_data_enforcement_points_item_dict = admin_agent_stops_report_response_data_enforcement_points_item_instance.to_dict()
# create an instance of AdminAgentStopsReportResponseDataEnforcementPointsItem from a dict
admin_agent_stops_report_response_data_enforcement_points_item_from_dict = AdminAgentStopsReportResponseDataEnforcementPointsItem.from_dict(admin_agent_stops_report_response_data_enforcement_points_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


