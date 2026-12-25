# AdminAgentStopsReportResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stop** | **object** |  | [optional] 
**ended** | **object** | total, tokens, jit, vault, approvals, and detail with every counter of the kill switch. | [optional] 
**enforcement_points** | [**List[AdminAgentStopsReportResponseDataEnforcementPointsItem]**](AdminAgentStopsReportResponseDataEnforcementPointsItem.md) |  | [optional] 
**worst_case** | [**AdminAgentStopsReportResponseDataWorstCase**](AdminAgentStopsReportResponseDataWorstCase.md) |  | [optional] 
**admitted_after_stop** | **List[object]** |  | [optional] 
**reported_after_stop** | **List[object]** |  | [optional] 
**refused_after_stop** | [**List[AdminAgentStopsReportResponseDataRefusedAfterStopItem]**](AdminAgentStopsReportResponseDataRefusedAfterStopItem.md) | Refusals at an enforcement point after the stop, from the audit entries &#x60;mcp.token.refused&#x60; and &#x60;mcp.request.refused&#x60;. An entry with &#x60;names_agent: false&#x60; is a count that an MCP server reported without naming the caller. | [optional] 
**records_waiting** | **int** | Action records of the organization that are stored and do not have their position in the chain yet. They are not in the two record lists until they have it. | [optional] 
**generated_at** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_report_response_data import AdminAgentStopsReportResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsReportResponseData from a JSON string
admin_agent_stops_report_response_data_instance = AdminAgentStopsReportResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsReportResponseData.to_json())

# convert the object into a dict
admin_agent_stops_report_response_data_dict = admin_agent_stops_report_response_data_instance.to_dict()
# create an instance of AdminAgentStopsReportResponseData from a dict
admin_agent_stops_report_response_data_from_dict = AdminAgentStopsReportResponseData.from_dict(admin_agent_stops_report_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


