# AdminAgentStopsKillSwitchTestLastResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**at** | **datetime** |  | [optional] 
**passed** | **bool** |  | [optional] 
**stop_ms** | **int** | How long the stop took. | [optional] 
**by** | **str** | The user who ran it. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_kill_switch_test_last_response_data import AdminAgentStopsKillSwitchTestLastResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsKillSwitchTestLastResponseData from a JSON string
admin_agent_stops_kill_switch_test_last_response_data_instance = AdminAgentStopsKillSwitchTestLastResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsKillSwitchTestLastResponseData.to_json())

# convert the object into a dict
admin_agent_stops_kill_switch_test_last_response_data_dict = admin_agent_stops_kill_switch_test_last_response_data_instance.to_dict()
# create an instance of AdminAgentStopsKillSwitchTestLastResponseData from a dict
admin_agent_stops_kill_switch_test_last_response_data_from_dict = AdminAgentStopsKillSwitchTestLastResponseData.from_dict(admin_agent_stops_kill_switch_test_last_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


