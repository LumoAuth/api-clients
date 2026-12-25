# AdminAgentStopsReportResponseDataWorstCase


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**latest_token_expiry** | **datetime** |  | [optional] 
**seconds_after_stop** | **int** |  | [optional] 
**seconds_remaining** | **int** |  | [optional] 
**still_open** | **bool** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_report_response_data_worst_case import AdminAgentStopsReportResponseDataWorstCase

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsReportResponseDataWorstCase from a JSON string
admin_agent_stops_report_response_data_worst_case_instance = AdminAgentStopsReportResponseDataWorstCase.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsReportResponseDataWorstCase.to_json())

# convert the object into a dict
admin_agent_stops_report_response_data_worst_case_dict = admin_agent_stops_report_response_data_worst_case_instance.to_dict()
# create an instance of AdminAgentStopsReportResponseDataWorstCase from a dict
admin_agent_stops_report_response_data_worst_case_from_dict = AdminAgentStopsReportResponseDataWorstCase.from_dict(admin_agent_stops_report_response_data_worst_case_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


