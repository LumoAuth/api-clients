# AbacUserAttributesResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**user_id** | **str** |  | [optional] 
**attributes** | **Dict[str, object]** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.abac_user_attributes_response import AbacUserAttributesResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AbacUserAttributesResponse from a JSON string
abac_user_attributes_response_instance = AbacUserAttributesResponse.from_json(json)
# print the JSON string representation of the object
print(AbacUserAttributesResponse.to_json())

# convert the object into a dict
abac_user_attributes_response_dict = abac_user_attributes_response_instance.to_dict()
# create an instance of AbacUserAttributesResponse from a dict
abac_user_attributes_response_from_dict = AbacUserAttributesResponse.from_dict(abac_user_attributes_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


