# CreateAuthorizationDetailsTypeResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**AuthorizationDetailsType**](AuthorizationDetailsType.md) |  | [optional] 
**message** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.create_authorization_details_type_response import CreateAuthorizationDetailsTypeResponse

# TODO update the JSON string below
json = "{}"
# create an instance of CreateAuthorizationDetailsTypeResponse from a JSON string
create_authorization_details_type_response_instance = CreateAuthorizationDetailsTypeResponse.from_json(json)
# print the JSON string representation of the object
print(CreateAuthorizationDetailsTypeResponse.to_json())

# convert the object into a dict
create_authorization_details_type_response_dict = create_authorization_details_type_response_instance.to_dict()
# create an instance of CreateAuthorizationDetailsTypeResponse from a dict
create_authorization_details_type_response_from_dict = CreateAuthorizationDetailsTypeResponse.from_dict(create_authorization_details_type_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


