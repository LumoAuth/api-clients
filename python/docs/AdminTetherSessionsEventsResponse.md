# AdminTetherSessionsEventsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **List[Dict[str, object]]** |  | [optional] 
**next_cursor** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_sessions_events_response import AdminTetherSessionsEventsResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherSessionsEventsResponse from a JSON string
admin_tether_sessions_events_response_instance = AdminTetherSessionsEventsResponse.from_json(json)
# print the JSON string representation of the object
print(AdminTetherSessionsEventsResponse.to_json())

# convert the object into a dict
admin_tether_sessions_events_response_dict = admin_tether_sessions_events_response_instance.to_dict()
# create an instance of AdminTetherSessionsEventsResponse from a dict
admin_tether_sessions_events_response_from_dict = AdminTetherSessionsEventsResponse.from_dict(admin_tether_sessions_events_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


