# AdminTetherPolicyUpdateRequestRedaction


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**builtin** | **bool** |  | [optional] 
**patterns** | [**List[AdminTetherPolicyUpdateRequestRedactionPatternsItem]**](AdminTetherPolicyUpdateRequestRedactionPatternsItem.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_policy_update_request_redaction import AdminTetherPolicyUpdateRequestRedaction

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherPolicyUpdateRequestRedaction from a JSON string
admin_tether_policy_update_request_redaction_instance = AdminTetherPolicyUpdateRequestRedaction.from_json(json)
# print the JSON string representation of the object
print(AdminTetherPolicyUpdateRequestRedaction.to_json())

# convert the object into a dict
admin_tether_policy_update_request_redaction_dict = admin_tether_policy_update_request_redaction_instance.to_dict()
# create an instance of AdminTetherPolicyUpdateRequestRedaction from a dict
admin_tether_policy_update_request_redaction_from_dict = AdminTetherPolicyUpdateRequestRedaction.from_dict(admin_tether_policy_update_request_redaction_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


