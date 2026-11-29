# GetAuthorizationDetailsTypeResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**AuthorizationDetailsType**](AuthorizationDetailsType.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.get_authorization_details_type_response import GetAuthorizationDetailsTypeResponse

# TODO update the JSON string below
json = "{}"
# create an instance of GetAuthorizationDetailsTypeResponse from a JSON string
get_authorization_details_type_response_instance = GetAuthorizationDetailsTypeResponse.from_json(json)
# print the JSON string representation of the object
print(GetAuthorizationDetailsTypeResponse.to_json())

# convert the object into a dict
get_authorization_details_type_response_dict = get_authorization_details_type_response_instance.to_dict()
# create an instance of GetAuthorizationDetailsTypeResponse from a dict
get_authorization_details_type_response_from_dict = GetAuthorizationDetailsTypeResponse.from_dict(get_authorization_details_type_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


