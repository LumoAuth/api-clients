# AdminAgentStopsRulesUpdateRequestRulesValue


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | **bool** |  | [optional] 
**threshold** | **int** |  | [optional] 
**response** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_rules_update_request_rules_value import AdminAgentStopsRulesUpdateRequestRulesValue

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsRulesUpdateRequestRulesValue from a JSON string
admin_agent_stops_rules_update_request_rules_value_instance = AdminAgentStopsRulesUpdateRequestRulesValue.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsRulesUpdateRequestRulesValue.to_json())

# convert the object into a dict
admin_agent_stops_rules_update_request_rules_value_dict = admin_agent_stops_rules_update_request_rules_value_instance.to_dict()
# create an instance of AdminAgentStopsRulesUpdateRequestRulesValue from a dict
admin_agent_stops_rules_update_request_rules_value_from_dict = AdminAgentStopsRulesUpdateRequestRulesValue.from_dict(admin_agent_stops_rules_update_request_rules_value_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


