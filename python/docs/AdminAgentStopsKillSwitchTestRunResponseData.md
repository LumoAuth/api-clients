# AdminAgentStopsKillSwitchTestRunResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**passed** | **bool** |  | [optional] 
**at** | **datetime** |  | [optional] 
**stop_ms** | **int** |  | [optional] 
**stop_id** | **int** | The stop of the test agent; its containment report is at /agent-stops/{stopId}. | [optional] 
**steps** | [**List[AdminAgentStopsKillSwitchTestRunResponseDataStepsItem]**](AdminAgentStopsKillSwitchTestRunResponseDataStepsItem.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_kill_switch_test_run_response_data import AdminAgentStopsKillSwitchTestRunResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsKillSwitchTestRunResponseData from a JSON string
admin_agent_stops_kill_switch_test_run_response_data_instance = AdminAgentStopsKillSwitchTestRunResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsKillSwitchTestRunResponseData.to_json())

# convert the object into a dict
admin_agent_stops_kill_switch_test_run_response_data_dict = admin_agent_stops_kill_switch_test_run_response_data_instance.to_dict()
# create an instance of AdminAgentStopsKillSwitchTestRunResponseData from a dict
admin_agent_stops_kill_switch_test_run_response_data_from_dict = AdminAgentStopsKillSwitchTestRunResponseData.from_dict(admin_agent_stops_kill_switch_test_run_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


