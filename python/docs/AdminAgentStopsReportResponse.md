# AdminAgentStopsReportResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**AdminAgentStopsReportResponseData**](AdminAgentStopsReportResponseData.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_report_response import AdminAgentStopsReportResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsReportResponse from a JSON string
admin_agent_stops_report_response_instance = AdminAgentStopsReportResponse.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsReportResponse.to_json())

# convert the object into a dict
admin_agent_stops_report_response_dict = admin_agent_stops_report_response_instance.to_dict()
# create an instance of AdminAgentStopsReportResponse from a dict
admin_agent_stops_report_response_from_dict = AdminAgentStopsReportResponse.from_dict(admin_agent_stops_report_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


