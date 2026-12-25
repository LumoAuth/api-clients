# AdminAgentStopsRulesResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**List[AdminAgentStopsRulesResponseDataItem]**](AdminAgentStopsRulesResponseDataItem.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_agent_stops_rules_response import AdminAgentStopsRulesResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminAgentStopsRulesResponse from a JSON string
admin_agent_stops_rules_response_instance = AdminAgentStopsRulesResponse.from_json(json)
# print the JSON string representation of the object
print(AdminAgentStopsRulesResponse.to_json())

# convert the object into a dict
admin_agent_stops_rules_response_dict = admin_agent_stops_rules_response_instance.to_dict()
# create an instance of AdminAgentStopsRulesResponse from a dict
admin_agent_stops_rules_response_from_dict = AdminAgentStopsRulesResponse.from_dict(admin_agent_stops_rules_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


