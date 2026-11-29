# AuthorizationDetailsType

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int32** |  | 
**Type** | **string** | The identifier that a request names in authorization_details[].type. Cannot change. | 
**Name** | **string** | Shown on the consent page. | 
**Description** | **NullableString** | Shown on the consent page under the name. | 
**AllowedFields** | **[]string** | The common fields that a request of this type may carry; null &#x3D; all of them. | 
**AllowedActions** | **[]string** | The values that actions may hold; null &#x3D; any value. | 
**CreatedAt** | **time.Time** |  | 
**UpdatedAt** | **time.Time** |  | 

## Methods

### NewAuthorizationDetailsType

`func NewAuthorizationDetailsType(id int32, type_ string, name string, description NullableString, allowedFields []string, allowedActions []string, createdAt time.Time, updatedAt time.Time, ) *AuthorizationDetailsType`

NewAuthorizationDetailsType instantiates a new AuthorizationDetailsType object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAuthorizationDetailsTypeWithDefaults

`func NewAuthorizationDetailsTypeWithDefaults() *AuthorizationDetailsType`

NewAuthorizationDetailsTypeWithDefaults instantiates a new AuthorizationDetailsType object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *AuthorizationDetailsType) GetId() int32`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *AuthorizationDetailsType) GetIdOk() (*int32, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *AuthorizationDetailsType) SetId(v int32)`

SetId sets Id field to given value.


### GetType

`func (o *AuthorizationDetailsType) GetType() string`

GetType returns the Type field if non-nil, zero value otherwise.

### GetTypeOk

`func (o *AuthorizationDetailsType) GetTypeOk() (*string, bool)`

GetTypeOk returns a tuple with the Type field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetType

`func (o *AuthorizationDetailsType) SetType(v string)`

SetType sets Type field to given value.


### GetName

`func (o *AuthorizationDetailsType) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AuthorizationDetailsType) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AuthorizationDetailsType) SetName(v string)`

SetName sets Name field to given value.


### GetDescription

`func (o *AuthorizationDetailsType) GetDescription() string`

GetDescription returns the Description field if non-nil, zero value otherwise.

### GetDescriptionOk

`func (o *AuthorizationDetailsType) GetDescriptionOk() (*string, bool)`

GetDescriptionOk returns a tuple with the Description field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDescription

`func (o *AuthorizationDetailsType) SetDescription(v string)`

SetDescription sets Description field to given value.


### SetDescriptionNil

`func (o *AuthorizationDetailsType) SetDescriptionNil(b bool)`

 SetDescriptionNil sets the value for Description to be an explicit nil

### UnsetDescription
`func (o *AuthorizationDetailsType) UnsetDescription()`

UnsetDescription ensures that no value is present for Description, not even an explicit nil
### GetAllowedFields

`func (o *AuthorizationDetailsType) GetAllowedFields() []string`

GetAllowedFields returns the AllowedFields field if non-nil, zero value otherwise.

### GetAllowedFieldsOk

`func (o *AuthorizationDetailsType) GetAllowedFieldsOk() (*[]string, bool)`

GetAllowedFieldsOk returns a tuple with the AllowedFields field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedFields

`func (o *AuthorizationDetailsType) SetAllowedFields(v []string)`

SetAllowedFields sets AllowedFields field to given value.


### SetAllowedFieldsNil

`func (o *AuthorizationDetailsType) SetAllowedFieldsNil(b bool)`

 SetAllowedFieldsNil sets the value for AllowedFields to be an explicit nil

### UnsetAllowedFields
`func (o *AuthorizationDetailsType) UnsetAllowedFields()`

UnsetAllowedFields ensures that no value is present for AllowedFields, not even an explicit nil
### GetAllowedActions

`func (o *AuthorizationDetailsType) GetAllowedActions() []string`

GetAllowedActions returns the AllowedActions field if non-nil, zero value otherwise.

### GetAllowedActionsOk

`func (o *AuthorizationDetailsType) GetAllowedActionsOk() (*[]string, bool)`

GetAllowedActionsOk returns a tuple with the AllowedActions field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedActions

`func (o *AuthorizationDetailsType) SetAllowedActions(v []string)`

SetAllowedActions sets AllowedActions field to given value.


### SetAllowedActionsNil

`func (o *AuthorizationDetailsType) SetAllowedActionsNil(b bool)`

 SetAllowedActionsNil sets the value for AllowedActions to be an explicit nil

### UnsetAllowedActions
`func (o *AuthorizationDetailsType) UnsetAllowedActions()`

UnsetAllowedActions ensures that no value is present for AllowedActions, not even an explicit nil
### GetCreatedAt

`func (o *AuthorizationDetailsType) GetCreatedAt() time.Time`

GetCreatedAt returns the CreatedAt field if non-nil, zero value otherwise.

### GetCreatedAtOk

`func (o *AuthorizationDetailsType) GetCreatedAtOk() (*time.Time, bool)`

GetCreatedAtOk returns a tuple with the CreatedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCreatedAt

`func (o *AuthorizationDetailsType) SetCreatedAt(v time.Time)`

SetCreatedAt sets CreatedAt field to given value.


### GetUpdatedAt

`func (o *AuthorizationDetailsType) GetUpdatedAt() time.Time`

GetUpdatedAt returns the UpdatedAt field if non-nil, zero value otherwise.

### GetUpdatedAtOk

`func (o *AuthorizationDetailsType) GetUpdatedAtOk() (*time.Time, bool)`

GetUpdatedAtOk returns a tuple with the UpdatedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUpdatedAt

`func (o *AuthorizationDetailsType) SetUpdatedAt(v time.Time)`

SetUpdatedAt sets UpdatedAt field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


