# AdminAgentStopsRulesUpdateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**rules** | [**Dict[str, AdminAgentStopsRulesUpdateRequestRulesValue]**](AdminAgentStopsRulesUpdateRequestRulesValue.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_rules_update_request import AdminAgentStopsRulesUpdateRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsRulesUpdateRequest from a JSON string
admin_agent_stops_rules_update_request_instance = AdminAgentStopsRulesUpdateRequest.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsRulesUpdateRequest.to_json())

# convert the object into a dict
admin_agent_stops_rules_update_request_dict = admin_agent_stops_rules_update_request_instance.to_dict()
# create an instance of AdminAgentStopsRulesUpdateRequest from a dict
admin_agent_stops_rules_update_request_from_dict = AdminAgentStopsRulesUpdateRequest.from_dict(admin_agent_stops_rules_update_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


