# CreateExternalUserIssuerRequestRequiredClaimsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**claim** | **str** |  | [optional] 
**value** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.create_external_user_issuer_request_required_claims_item import CreateExternalUserIssuerRequestRequiredClaimsItem

# TODO update the JSON string below
json = "{}"
# create an instance of CreateExternalUserIssuerRequestRequiredClaimsItem from a JSON string
create_external_user_issuer_request_required_claims_item_instance = CreateExternalUserIssuerRequestRequiredClaimsItem.from_json(json)
# print the JSON string representation of the object
print(CreateExternalUserIssuerRequestRequiredClaimsItem.to_json())

# convert the object into a dict
create_external_user_issuer_request_required_claims_item_dict = create_external_user_issuer_request_required_claims_item_instance.to_dict()
# create an instance of CreateExternalUserIssuerRequestRequiredClaimsItem from a dict
create_external_user_issuer_request_required_claims_item_from_dict = CreateExternalUserIssuerRequestRequiredClaimsItem.from_dict(create_external_user_issuer_request_required_claims_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


