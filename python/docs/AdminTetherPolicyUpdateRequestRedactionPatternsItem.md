# AdminTetherPolicyUpdateRequestRedactionPatternsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | [optional] 
**regex** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_policy_update_request_redaction_patterns_item import AdminTetherPolicyUpdateRequestRedactionPatternsItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherPolicyUpdateRequestRedactionPatternsItem from a JSON string
admin_tether_policy_update_request_redaction_patterns_item_instance = AdminTetherPolicyUpdateRequestRedactionPatternsItem.from_json(json)
# print the JSON string representation of the object
print(AdminTetherPolicyUpdateRequestRedactionPatternsItem.to_json())

# convert the object into a dict
admin_tether_policy_update_request_redaction_patterns_item_dict = admin_tether_policy_update_request_redaction_patterns_item_instance.to_dict()
# create an instance of AdminTetherPolicyUpdateRequestRedactionPatternsItem from a dict
admin_tether_policy_update_request_redaction_patterns_item_from_dict = AdminTetherPolicyUpdateRequestRedactionPatternsItem.from_dict(admin_tether_policy_update_request_redaction_patterns_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


